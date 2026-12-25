//! Drawing the scene: every layer of a frame, and the captures taken on the
//! way.

use mcsapi::WindowId;
use smithay::{
    backend::renderer::{Bind, Color32F, Frame, Renderer},
    utils::{Physical, Rectangle, Scale, Size, Transform},
};

use super::{
    Host, Result,
    backend::Backend,
    blurs::redrawn_area,
    cursor,
    damage::surface_damage,
    painted::Painted,
    pictures::copy_windows,
    readback::{FrameCaptures, read_frame},
    stage::{Layers, Stage},
    surfaces::draw_cursor,
};
use crate::{Blur, Shell, frames::Laps};

/// What [`Host::draw`] did with the scene.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Scene {
    /// Drew it, all of it or where it changed, and copied it to the screen.
    Drawn,
    /// Left it as it was and copied it with the cursor somewhere else.
    Cursor,
    /// Left it, and the screen, as they were.
    Unchanged,
}

impl<S: Shell> Host<S> {
    /// Draws a frame of `painted` and what clients show, and copies it to the
    /// screen. `partial` is the box the meshes changed in (itself none when
    /// they did not), where the frame may be drawn in part at all.
    pub(super) fn draw(
        &mut self,
        size: Size<i32, Physical>,
        mut painted: Painted,
        cursor_drawn: cursor::Drawn,
        in_scene: bool,
        partial: Option<Option<Rectangle<i32, Physical>>>,
    ) -> Result<(FrameCaptures, Scene)> {
        let placements = &painted.placements;
        let scale = Scale::from(1.0);
        let screen_px = [size.w as u32, size.h as u32];
        let full = Rectangle::from_size(size);

        let offscreen = self.backend.offscreen();
        self.make_scene(size)?;
        self.learn_capture_formats();
        let blits = self.dmabuf_blits();
        // Windows a capture draws on their own, after the frame.
        let alone: Vec<WindowId> = self
            .windows
            .keys()
            .copied()
            .filter(|&id| self.drawn_alone(id))
            .collect();
        let gl = self.gl()?;
        self.update_painter(&gl)?;
        let elements = self.gather_elements(placements);

        // What the surfaces changed since the scene was last drawn. Kept up
        // on every frame, and used on one that may redraw only part of it.
        let changed = surface_damage(&mut self.seen, elements.all(), scale);
        let area = match partial {
            Some(meshes) => {
                let changed = changed.into_iter().chain(meshes);
                let blurs: Vec<&Blur> = painted.blurs.iter().chain(elements.blurs()).collect();
                let Some(area) = redrawn_area(changed, &blurs, full) else {
                    return self.move_cursor(size, cursor_drawn);
                };
                Some(area)
            }
            None => None,
        };
        // Where this frame draws, and where the screen changes: all of it,
        // or the area the surfaces and the blurs they reach changed.
        let clip = area.unwrap_or(full);
        // The scene is bound only once this frame is known to draw: on
        // llvmpipe binding it cost a cursor-only frame some 7 ms, five
        // times what the rest of it took.
        let (renderer, mut framebuffer) = match (&mut self.backend, &mut self.scene) {
            (backend, Some(scene)) if offscreen => {
                let renderer = backend.renderer();
                let framebuffer = renderer.bind(scene)?;
                (renderer, framebuffer)
            }
            (Backend::Winit(backend), _) => backend.bind()?,
            #[cfg(feature = "kms")]
            (Backend::Kms(_), _) => unreachable!("the bare seat always draws offscreen"),
        };

        // The background is drawn only where no opaque window covers it.
        // Under two tiled windows the wallpaper was filled in full every
        // frame and almost none of it seen; on a GPU at its lowest clock it
        // was the costliest layer of the frame.
        let covered = elements.covered(placements, scale);
        if !covered.is_empty() {
            painted.background.keep(&full.subtract_rects(covered));
        }

        let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
        let mut stage = Stage {
            laps: Laps::start(&gl),
            layers: Layers {
                gl: &gl,
                screen: screen_px,
                area,
            },
            painter: self.painter.as_mut().expect("created above"),
            blurrer: &mut self.blurrer,
            blur_unavailable: &mut self.blur_unavailable,
            scale,
        };
        frame.clear(Color32F::new(0.06, 0.09, 0.16, 1.0), &[clip])?;
        stage.lap("clear");
        stage.below_windows(&mut frame, &mut painted.background, &elements)?;
        stage.windows(&mut frame, placements, painted.decorations, &elements)?;
        // The windows as they are now, before the chrome's blur and panels
        // cover them.
        if self.wants_pictures {
            copy_windows(&gl, stage.painter, &mut self.pictures, screen_px)?;
        } else if let Some(pictures) = self.pictures.take() {
            stage.painter.free(pictures.id);
        }
        stage.above_windows(&mut frame, &painted.blurs, &mut painted.chrome, &elements)?;
        // Locked: the session is drawn as usual, then covered.
        let locked = self.lock.locked;
        if locked {
            frame.clear(Color32F::new(0.06, 0.09, 0.16, 1.0), &[clip])?;
            stage.surfaces(&mut frame, &elements.lock)?;
        }
        let wants_clean = self.captures.iter().any(|c| c.exclude_overlay);
        let wants_full = self.captures.iter().any(|c| !c.exclude_overlay);
        let bare = (wants_clean || self.screen_capture.wants(false, |id| alone.contains(&id)))
            .then(|| read_frame(&gl, screen_px));
        self.screen_capture.draw_dmabuf(&gl, &blits, false, size.h);
        // Paint the topmost Skydive GPUI overlay and agent cursor after
        // clean capture readback so agent screenshots never see their own
        // annotations or cursor.
        if locked {
            painted.skydive_overlay.0.clear();
        }
        stage.paint(&mut painted.skydive_overlay);
        if matches!(cursor_drawn, cursor::Drawn::Painted) {
            stage.paint(&mut painted.cursor);
        }
        stage.painter.forget();
        // Held with the frame's other client buffers below.
        let mut cursor_elements = Vec::new();
        let mut over = None;
        if in_scene {
            cursor_elements = draw_cursor(&mut frame, cursor_drawn)?;
        } else {
            over = Some(cursor_drawn);
        }
        let with_cursor = (wants_full || self.screen_capture.wants(true, |id| alone.contains(&id)))
            .then(|| read_frame(&gl, screen_px));
        self.screen_capture.draw_dmabuf(&gl, &blits, true, size.h);
        // Not waited on: offscreen, the copy to the screen reads this frame
        // on the same context after it, and the fence that copy ends with
        // covers both.
        let _sync = frame.finish()?;
        stage.lap("end");
        stage
            .laps
            .log(i64::from(clip.size.w) * i64::from(clip.size.h));
        if locked {
            self.lock.drawn();
        }
        drop(framebuffer);
        let drew_alone = self.draw_windows_alone(&gl, placements, &elements.windows, &alone);
        // The GPU may still be reading the client buffers; they stay held
        // until the frame is on screen (see `Kms::in_flight`). Before the
        // copy to the screen, so a frame that then fails to reach it does
        // not release them early either.
        #[cfg(feature = "kms")]
        if let Backend::Kms(k) = &mut self.backend {
            elements.hold(&mut k.in_flight, cursor_elements);
        }
        #[cfg(not(feature = "kms"))]
        drop(cursor_elements);
        if bare.is_some() || with_cursor.is_some() || !blits.is_empty() || drew_alone {
            self.deliver_captures(bare.as_ref(), with_cursor.as_ref());
        }
        let captures = FrameCaptures {
            full: with_cursor.filter(|_| wants_full),
            clean: bare.filter(|_| wants_clean),
        };
        self.show(size, over, area)?;
        Ok((captures, Scene::Drawn))
    }
}
