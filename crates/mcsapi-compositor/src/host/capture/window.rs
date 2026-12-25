//! Captures of one window, drawn on its own so nothing over it is shared.

use mcsapi::WindowId;
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind as _, Color32F, Frame as _, Offscreen, Renderer as _,
            element::{Element as _, RenderElement as _},
            gles::{GlesRenderer, GlesTexture},
        },
    },
    utils::{Buffer as BufferCoord, Logical, Rectangle, Scale, Size, Transform as Turn},
    wayland::dmabuf::get_dmabuf,
};
use tracing::warn;

use super::{
    super::{Backend, Host, bounds::WindowElement, readback::read_frame},
    Captures, Drawn, Source,
    shm::fits,
};
use crate::{Blur, Placement, Shell};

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
        gl: &glow::Context,
        request: usize,
        rect: Rectangle<i32, Logical>,
        elements: &[WindowElement],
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
                    |_| read_frame(gl, [size.0 as u32, size.1 as u32]),
                )
            })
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
    elements: &[WindowElement],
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

impl<S: Shell + 'static> Host<S> {
    /// Whether a capture of window `id` draws it on its own: its
    /// surfaces can be drawn without the rest.
    pub(in crate::host) fn drawn_alone(&self, id: WindowId) -> bool {
        self.windows.contains_key(&id)
    }

    /// Draws each capture of a window in `alone` on its own, after the
    /// frame: its `surfaces` (as the frame drew them, one entry per
    /// placement) into the capture's buffer. Whether there were any.
    pub(in crate::host) fn draw_windows_alone(
        &mut self,
        gl: &glow::Context,
        placements: &[Placement],
        surfaces: &[(Vec<Blur>, Vec<WindowElement>)],
        alone: &[WindowId],
    ) -> bool {
        let requests = self.screen_capture.windows_alone(|id| alone.contains(&id));
        let mut drew = false;
        for &(request, window) in &requests {
            // Not drawn this frame until it is, whatever it was last.
            self.screen_capture.pending[request].drawn = Drawn::Not;
            self.screen_capture.pending[request].alone = None;
            if self.lock.locked {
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
            let renderer = self.backend.renderer();
            self.screen_capture
                .draw_alone(renderer, gl, request, rect, elements);
            drew = true;
        }
        // Drawing elsewhere took a window's own surface off the context;
        // it is made current again for the swap that follows.
        if drew
            && !self.backend.offscreen()
            && let Backend::Winit(backend) = &mut self.backend
            && let Err(e) = backend.bind()
        {
            warn!(error = %e, "cannot draw to the window again after a capture");
        }
        !requests.is_empty()
    }
}
