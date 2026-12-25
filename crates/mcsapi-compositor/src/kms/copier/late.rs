//! Which clients' drawings are copied at once and which wait for a frame.

use smithay::{reexports::wayland_server::protocol::wl_surface::WlSurface, utils::IsAlive};

/// Surfaces that drew more than once since the last frame. A game may draw
/// a thousand times a second, and only what a frame shows is worth copying:
/// the first drawing at once, so that the frame need not wait for it, and
/// then the last one.
#[derive(Debug, Default)]
pub(crate) struct Late {
    frame: u64,
    surfaces: Vec<WlSurface>,
}

impl Late {
    /// The frame that is drawn next.
    pub(crate) fn frame(&self) -> u64 {
        self.frame
    }

    /// Has the next frame copy `surface`.
    pub(crate) fn wait(&mut self, surface: &WlSurface) {
        if !self.surfaces.contains(surface) {
            self.surfaces.push(surface.clone());
        }
    }

    pub(crate) fn waits(&self) -> bool {
        !self.surfaces.is_empty()
    }

    /// The surfaces to copy for the frame that is drawn now.
    pub(crate) fn take(&mut self) -> Vec<WlSurface> {
        self.frame += 1;
        let mut surfaces = std::mem::take(&mut self.surfaces);
        surfaces.retain(IsAlive::alive);
        surfaces
    }
}
