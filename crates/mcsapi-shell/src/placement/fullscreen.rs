//! What a fullscreen window hides.

use mcsapi::{Geometry, WindowId};

use super::{Edges, Extent, Placement};

#[cfg(test)]
mod tests;

impl Placement {
    /// Whether the window has all of its display, and is not on its way
    /// there.
    #[must_use]
    pub fn is_fullscreen(&self) -> bool {
        self.extent == Extent::Fullscreen && self.motion.is_none()
    }

    /// Whether the window lies loose over the others, as a dialog does.
    fn floats(&self) -> bool {
        self.extent == Extent::Usual && self.tiled == Edges::NONE
    }

    /// The windows of `placements`, bottom to top, that a fullscreen one
    /// above them hides.
    #[must_use]
    pub fn hidden(placements: &[Self]) -> Vec<WindowId> {
        let above = |at: usize| placements[at + 1..].iter();
        let hides = |under: &Self, over: &Self| {
            over.is_fullscreen() && under.motion.is_none() && over.frame.contains_rect(under.frame)
        };
        placements
            .iter()
            .enumerate()
            .filter(|(at, under)| above(*at).any(|over| hides(under, over)))
            .map(|(_, under)| under.window)
            .collect()
    }

    /// The fullscreen window in front on `display`. Dialogs and other loose
    /// windows over it don't count, and one under a tile is not in front.
    #[must_use]
    pub fn fullscreen_on(placements: &[Self], display: Geometry) -> Option<WindowId> {
        placements
            .iter()
            .rev()
            .filter(|p| p.frame.overlaps(display))
            .find(|p| !p.floats())
            .filter(|p| p.is_fullscreen())
            .map(|p| p.window)
    }
}
