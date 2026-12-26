//! Copying the frame drawn offscreen onto the displays.

use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::{
        Bind, Color32F, Frame, Renderer, Texture,
        element::surface::WaylandSurfaceRenderElement,
        gles::{GlesRenderer, GlesTexture},
    },
    desktop::utils::OutputPresentationFeedback,
    utils::{Physical, Rectangle, Size, Transform},
};
use tracing::warn;

use super::{
    Kms, QUEUED_FRAMES, Result,
    displays::{Display, Queued},
};
use mcsapi_scene::{cursor::Drawn, held::Held, surfaces::draw_cursor};

impl Kms {
    /// Copies `scene`, the frame drawn offscreen, to every display, turned by
    /// `transform`, with the feedback for when the output shows it. `damage`
    /// says where a buffer needs it, given how many frames old the buffer is.
    /// # Errors
    /// When the output's own display fails; the others are let be.
    pub fn present(
        &mut self,
        scene: &GlesTexture,
        transform: Transform,
        feedback: Option<OutputPresentationFeedback>,
        cursor: Option<Drawn>,
        damage: &dyn Fn(usize) -> Vec<Rectangle<i32, Physical>>,
    ) -> Result {
        // The output's buffer is copied only where `damage` says, so a moved
        // pointer or a changed line costs a few small copies rather than the
        // screen's worth of pixels, which is what a frame costs where the
        // processor does the copying. The other displays get the whole frame.
        let mut feedback = feedback;
        let mut cursor = cursor;
        for (i, display) in self.displays.iter_mut().enumerate() {
            let output = i == 0;
            // One that cannot take another frame yet skips this one.
            if !output && display.queued.len() >= QUEUED_FRAMES {
                continue;
            }
            // The pointer goes over the frame the output shows: the other
            // displays show the scene scaled, where the cursor's surface
            // elements, drawn in the scene's coordinates, have no place.
            let drawn_cursor = output.then(|| cursor.take()).flatten();
            let damage = output.then_some(damage);
            match copy(
                &mut self.renderer,
                display,
                scene,
                transform,
                drawn_cursor,
                damage,
            ) {
                Ok(cursor_elements) => display.queued.push_back(if output {
                    let mut elements = std::mem::take(&mut self.in_flight);
                    elements.hold(cursor_elements);
                    Queued {
                        elements,
                        feedback: feedback.take(),
                    }
                } else {
                    Queued {
                        elements: Held::default(),
                        feedback: None,
                    }
                }),
                Err(e) if output => return Err(e),
                Err(e) => {
                    let connector = display.connector;
                    warn!(?connector, error = %e, "cannot show the frame");
                }
            }
        }
        Ok(())
    }
}

/// Copies `scene` onto the next scanout buffer of `display`, scaled to fit
/// with its aspect kept, and queues the buffer for the next vblank.
fn copy(
    renderer: &mut GlesRenderer,
    display: &mut Display,
    scene: &GlesTexture,
    transform: Transform,
    cursor: Option<Drawn>,
    damage: Option<&dyn Fn(usize) -> Vec<Rectangle<i32, Physical>>>,
) -> Result<Vec<WaylandSurfaceRenderElement<GlesRenderer>>> {
    let (w, h) = display.mode.size();
    let size = Size::<i32, Physical>::from((i32::from(w), i32::from(h)));
    let full = Rectangle::from_size(size);
    let scene_size = scene.size();
    let dst = fit((scene_size.w, scene_size.h), (size.w, size.h));
    let (mut dmabuf, age) = display.surface.next_buffer()?;
    // A frame that fills the display is copied where it changed; one fitted
    // to a display of another shape, in whole.
    let damage = match damage {
        Some(damage) if dst == full => damage(usize::from(age)),
        _ => vec![full],
    };
    let mut framebuffer = renderer.bind(&mut dmabuf)?;
    let mut frame = renderer.render(&mut framebuffer, size, Transform::Normal)?;
    // The bars beside or under a frame of another shape.
    if dst != full {
        frame.clear(Color32F::new(0.0, 0.0, 0.0, 1.0), &[full])?;
    }
    Frame::render_texture_from_to(
        &mut frame,
        scene,
        Rectangle::from_size(scene_size).to_f64(),
        dst,
        // Relative to `dst`, which is the display here, or all of it.
        &damage,
        &[],
        transform,
        1.0,
    )?;
    // The cursor goes over the scene, where the scene fills the display:
    // its coordinates are the output's. A display of another shape shows
    // the scene fitted, which a cursor's surfaces cannot follow.
    let drawn_elements = match cursor {
        Some(cursor) if dst == full => draw_cursor(&mut frame, cursor)?,
        _ => Vec::new(),
    };
    let sync = frame.finish()?;
    drop(framebuffer);
    // The fence goes with the buffer: the flip waits on it in the kernel
    // (`IN_FENCE_FD`), or Smithay waits on it here where the plane takes no
    // fence. Nothing relies on the driver ordering the flip after the
    // drawing by itself.
    display.surface.queue_buffer(Some(sync), Some(damage), ())?;
    Ok(drawn_elements)
}

/// Where a frame of size `frame` goes on a display of size `screen`: as
/// large as fits with its aspect kept, centred.
fn fit(frame: (i32, i32), screen: (i32, i32)) -> Rectangle<i32, Physical> {
    let (fw, fh) = (i64::from(frame.0.max(1)), i64::from(frame.1.max(1)));
    let (sw, sh) = (i64::from(screen.0), i64::from(screen.1));
    // Full width if the frame is the wider of the two, else full height.
    let (w, h) = if sw * fh <= sh * fw {
        (sw, sw * fh / fw)
    } else {
        (sh * fw / fh, sh)
    };
    let [x, y, w, h] = [(sw - w) / 2, (sh - h) / 2, w, h].map(Nearest::<i32>::nearest);
    Rectangle::new((x, y).into(), (w, h).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_fits_a_display_of_another_shape() {
        // The same shape fills it.
        assert_eq!(
            fit((1920, 1080), (1280, 720)),
            Rectangle::new((0, 0).into(), (1280, 720).into())
        );
        // 16:9 on 4:3: bars above and below.
        assert_eq!(
            fit((1920, 1080), (1024, 768)),
            Rectangle::new((0, 96).into(), (1024, 576).into())
        );
        // 4:3 on 16:9: bars at the sides.
        assert_eq!(
            fit((1024, 768), (1920, 1080)),
            Rectangle::new((240, 0).into(), (1440, 1080).into())
        );
    }
}
