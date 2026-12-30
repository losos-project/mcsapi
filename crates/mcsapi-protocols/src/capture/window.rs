//! Captures of one window, drawn on its own so nothing over it is shared.

use super::CaptureHandler;
use mcsapi::WindowId;
use mcsapi_nearest::Nearest as _;
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind as _, Color32F, Frame as _, Offscreen, Renderer as _,
            element::RenderElement,
            gles::{GlesRenderer, GlesTexture},
        },
    },
    utils::{Buffer as BufferCoord, Logical, Rectangle, Scale, Size, Transform as Turn},
    wayland::dmabuf::get_dmabuf,
};
use tracing::warn;

use super::{Captures, Drawn, Source, shm::fits};
use mcsapi_gl::Gl;
use mcsapi_scene::readback::read_frame;
use mcsapi_shell::{Blur, Placement};

impl Captures {
    /// The captures of windows `alone` says are drawn on their own: each
    /// request's index and its window.
    fn windows_alone(&self, alone: impl Fn(WindowId) -> bool) -> Vec<(usize, WindowId)> {
        self.pending
            .iter()
            .enumerate()
            .filter_map(|(i, r)| match r.source {
                Source::Window(id) if alone(id) => Some((i, id)),
                _ => None,
            })
            .collect()
    }

    /// Draws `elements`, a window's surfaces where they are on screen,
    /// alone into capture `request`'s buffer, `rect` being where the window
    /// is. A dma-buf is drawn into directly; shared memory gets a picture
    /// read back from a texture of the window's size, written when the
    /// frame is delivered.
    fn draw_alone(
        &mut self,
        renderer: &mut GlesRenderer,
        gl: &Gl,
        request: usize,
        rect: Rectangle<i32, Logical>,
        elements: &[impl RenderElement<GlesRenderer>],
    ) {
        let pending = &mut self.pending[request];
        let size = (rect.size.w, rect.size.h);
        if !fits(&pending.buffer, size) || rect.is_empty() {
            // Failed for its constraints when delivered.
            return;
        }
        let result = match get_dmabuf(&pending.buffer).cloned() {
            // A dma-buf's first row is the picture's top, as a screen's is.
            Ok(mut dmabuf) => {
                draw_window(renderer, &mut dmabuf, rect, elements, Turn::Normal, |_| ())
            }
            Err(_) => Offscreen::<GlesTexture>::create_buffer(
                renderer,
                Fourcc::Abgr8888,
                Size::<i32, BufferCoord>::from(size),
            )
            .map_err(|e| e.to_string())
            .and_then(|mut texture| {
                // Drawn as the frame is, so the read back turns it the
                // same way.
                draw_window(
                    renderer,
                    &mut texture,
                    rect,
                    elements,
                    Turn::Flipped180,
                    |renderer| {
                        let gl = gl.outside_frame(renderer)?;
                        read_frame(&gl, [size.0.nearest(), size.1.nearest()])
                    },
                )
            })
            .and_then(|picture| picture.map_err(|e| e.to_string()))
            .map(|picture| pending.alone = Some(picture)),
        };
        pending.drawn = match result {
            Ok(()) => Drawn::Done,
            Err(e) => {
                warn!(error = %e, "cannot draw a window on its own for a capture");
                Drawn::Failed
            }
        };
    }
}

/// Draws a window's `elements` into `target`, of `rect`'s size, moved so
/// `rect`'s corner is the target's and turned by `turn`, then hands `read`
/// the finished target while it is still bound.
fn draw_window<T, R>(
    renderer: &mut GlesRenderer,
    target: &mut T,
    rect: Rectangle<i32, Logical>,
    elements: &[impl RenderElement<GlesRenderer>],
    turn: Turn,
    read: impl FnOnce(&mut GlesRenderer) -> R,
) -> Result<R, String>
where
    GlesRenderer: smithay::backend::renderer::Bind<T>,
{
    let scale = Scale::from(1.0);
    let size = rect.size.to_physical(1);
    let origin = rect.loc.to_physical(1);
    let full = Rectangle::from_size(size);
    let mut framebuffer = renderer.bind(target).map_err(|e| e.to_string())?;
    {
        let mut frame = renderer
            .render(&mut framebuffer, size, turn)
            .map_err(|e| e.to_string())?;
        frame
            .clear(Color32F::new(0.0, 0.0, 0.0, 1.0), &[full])
            .map_err(|e| e.to_string())?;
        for element in elements.iter().rev() {
            let mut dst = element.geometry(scale);
            dst.loc -= origin;
            let Some(visible) = dst.intersection(full) else {
                continue;
            };
            // Damage is relative to `dst`.
            let damage = Rectangle::new(visible.loc - dst.loc, visible.size);
            element
                .draw(&mut frame, element.src(), dst, &[damage], &[])
                .map_err(|e| e.to_string())?;
        }
        // Waited on: the client reads a dma-buf as soon as it is told the
        // frame is ready.
        let sync = frame.finish().map_err(|e| e.to_string())?;
        if sync.wait().is_err() {
            return Err("interrupted waiting for the drawing to finish".into());
        }
    }
    drop(framebuffer);
    Ok(read(renderer))
}

impl Captures {
    /// Draws each capture of a window in `alone` on its own, after the
    /// frame: its `surfaces` (as the frame drew them, one entry per
    /// placement) into the capture's buffer. Whether there were any.
    pub fn draw_windows_alone<D: CaptureHandler, E: RenderElement<GlesRenderer>>(
        host: &mut D,
        gl: &Gl,
        placements: &[Placement],
        surfaces: &[(Vec<Blur>, Vec<E>)],
        alone: &[WindowId],
    ) -> bool {
        let requests = host.captures().windows_alone(|id| alone.contains(&id));
        let mut drew = false;
        for &(request, window) in &requests {
            // Not drawn this frame until it is, whatever it was last.
            let pending = &mut host.captures().pending[request];
            pending.drawn = Drawn::Not;
            pending.alone = None;
            if host.locked() {
                continue;
            }
            let Some((p, (_, elements))) = placements
                .iter()
                .zip(surfaces)
                .find(|(p, _)| p.window == window)
            else {
                continue;
            };
            let rect = Rectangle::new(p.client.loc, p.client.size);
            let (renderer, captures) = host.capture_renderer();
            captures.draw_alone(renderer, gl, request, rect, elements);
            drew = true;
        }
        if drew {
            host.drew_elsewhere();
        }
        !requests.is_empty()
    }
}
