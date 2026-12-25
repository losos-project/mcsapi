//! Clients' drawings on the GPU, for a frame the processor draws.
//!
//! Smithay imports a surface's buffer into the renderer that asks, and keeps
//! the texture under that renderer's id. [`Copying`] asks in the name of the
//! frame's renderer and brings the pixels over from the GPU, so everything
//! after it draws the surface as it draws any other.

use std::cell::RefCell;

use smithay::{
    backend::{
        allocator::{Buffer as _, Fourcc, dmabuf::Dmabuf, format::has_alpha},
        renderer::{
            ImportMem as _, Texture as _,
            gles::{GlesError, GlesRenderer, GlesTexture, ffi},
            utils::{RendererSurfaceStateUserData, import_surface},
        },
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Buffer as BufferCoord, Rectangle},
    wayland::{
        compositor::{SurfaceData, TraversalAction, with_states, with_surface_tree_downward},
        dmabuf::get_dmabuf,
    },
};
use tracing::{debug, warn};

use mcsapi_kms::Copier;

mod renderer;

/// The renderer of the frame, importing buffers by way of the GPU's copy.
#[derive(Debug)]
pub(super) struct Copying<'a> {
    pub(super) renderer: &'a mut GlesRenderer,
    pub(super) copier: &'a mut Copier,
}

/// What was last copied of a surface, to copy only what changed since.
struct Copied {
    texture: GlesTexture,
    opaque: bool,
    /// The frame it was copied for.
    frame: u64,
}

impl Copied {
    /// Whether the next buffer's pixels can go into the same texture.
    fn fits(&self, buffer: &Dmabuf) -> bool {
        self.texture.size() == buffer.size() && self.opaque != has_alpha(buffer.format().code)
    }
}

impl Copying<'_> {
    /// Copies what `surface` and those below it drew on the GPU and nobody
    /// copied yet, but for those copied since the last frame.
    pub(super) fn tree(&mut self, surface: &WlSurface) {
        with_surface_tree_downward(
            surface,
            (),
            |_, _, ()| TraversalAction::DoChildren(()),
            |surface, states, ()| {
                // Shared memory is copied when a frame draws it.
                if !Self::on_the_gpu(states) {
                    return;
                }
                if self.copied_for_this_frame(states) {
                    self.copier.late.wait(surface);
                } else {
                    self.surface(states);
                }
            },
            |_, _, ()| true,
        );
    }

    /// Copies what was left for the frame that is drawn now.
    pub(super) fn rest(&mut self) {
        for surface in self.copier.late.take() {
            with_states(&surface, |states| {
                if Self::on_the_gpu(states) {
                    self.surface(states);
                }
            });
        }
    }

    fn surface(&mut self, states: &SurfaceData) {
        // Smithay calls `import_buffer` for a new buffer only.
        if let Err(error) = import_surface(self, states) {
            warn!(%error, "cannot copy what a client drew on the GPU");
        }
    }

    fn copied_for_this_frame(&self, states: &SurfaceData) -> bool {
        let kept = states.data_map.get::<RefCell<Option<Copied>>>();
        kept.is_some_and(|kept| {
            let frame = kept.borrow().as_ref().map(|copied| copied.frame);
            frame == Some(self.copier.late.frame())
        })
    }

    fn on_the_gpu(states: &SurfaceData) -> bool {
        let state = states.data_map.get::<RendererSurfaceStateUserData>();
        state
            .and_then(|state| state.lock().ok())
            .is_some_and(|state| {
                state
                    .buffer()
                    .is_some_and(|buffer| get_dmabuf(buffer).is_ok())
            })
    }

    fn import(
        &mut self,
        buffer: &Dmabuf,
        states: &SurfaceData,
        damage: &[Rectangle<i32, BufferCoord>],
    ) -> Result<GlesTexture, GlesError> {
        let kept = states
            .data_map
            .get_or_insert(|| RefCell::new(None::<Copied>));
        let mut kept = kept.borrow_mut();
        let whole = Rectangle::from_size(buffer.size());
        let old = kept.take().filter(|copied| copied.fits(buffer));
        let area = match &old {
            // One box around it: each copy waits for the GPU once.
            Some(_) => damage.iter().copied().reduce(Rectangle::merge),
            None => Some(whole),
        };
        let area = area.and_then(|area| area.intersection(whole));
        let renderer = &mut *self.renderer;
        let texture = match (old, area) {
            (Some(Copied { texture, .. }), None) => texture,
            (Some(Copied { texture, .. }), Some(area)) => {
                let id = texture.tex_id();
                self.copier
                    .copy(buffer, area, |pixels| {
                        Self::update(renderer, id, area, pixels)
                    })
                    .map_err(|e| Self::failed(&*e))??;
                texture
            }
            (None, _) => {
                let format = if has_alpha(buffer.format().code) {
                    Fourcc::Abgr8888
                } else {
                    Fourcc::Xbgr8888
                };
                self.copier
                    .copy(buffer, whole, |pixels| {
                        renderer.import_memory(pixels, format, whole.size, false)
                    })
                    .map_err(|e| Self::failed(&*e))??
            }
        };
        *kept = Some(Copied {
            texture: texture.clone(),
            opaque: !has_alpha(buffer.format().code),
            frame: self.copier.late.frame(),
        });
        Ok(texture)
    }

    /// Writes `pixels`, of `area` alone, into the texture `id`. Smithay's
    /// `update_memory` wants the whole picture's.
    fn update(
        renderer: &mut GlesRenderer,
        id: u32,
        area: Rectangle<i32, BufferCoord>,
        pixels: &[u8],
    ) -> Result<(), GlesError> {
        // SAFETY: the texture is this context's, at least as large as `area`,
        // and `pixels` holds four bytes for each of its pixels.
        renderer.with_context(|gl| unsafe {
            gl.BindTexture(ffi::TEXTURE_2D, id);
            gl.TexSubImage2D(
                ffi::TEXTURE_2D,
                0,
                area.loc.x,
                area.loc.y,
                area.size.w,
                area.size.h,
                ffi::RGBA,
                ffi::UNSIGNED_BYTE,
                pixels.as_ptr().cast(),
            );
            gl.BindTexture(ffi::TEXTURE_2D, 0);
        })
    }

    fn failed(error: &dyn std::error::Error) -> GlesError {
        debug!(%error, "the GPU did not copy a buffer");
        GlesError::MappingError
    }
}
