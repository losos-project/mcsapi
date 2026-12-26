//! Which clients' drawings are copied at once and which wait for a frame.

use smithay::{reexports::wayland_server::protocol::wl_surface::WlSurface, utils::IsAlive};

/// Surfaces that drew more than once since the last frame. A game may draw
/// a thousand times a second, and only what a frame shows is worth copying:
/// the first drawing at once, so that the frame need not wait for it, and
/// then the last one.
#[derive(Debug, Default)]
pub struct Late {
    frame: u64,
    surfaces: Vec<WlSurface>,
}

impl Late {
    /// The frame that is drawn next.
    #[must_use]
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// Has the next frame copy `surface`.
    pub fn wait(&mut self, surface: &WlSurface) {
        if !self.surfaces.contains(surface) {
            self.surfaces.push(surface.clone());
        }
    }

    /// Whether anything waits for the next frame.
    #[must_use]
    pub fn waits(&self) -> bool {
        !self.surfaces.is_empty()
    }

    /// The surfaces to copy for the frame that is drawn now.
    pub fn take(&mut self) -> Vec<WlSurface> {
        self.frame += 1;
        let mut surfaces = std::mem::take(&mut self.surfaces);
        surfaces.retain(IsAlive::alive);
        surfaces
    }
}
