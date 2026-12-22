//! Where a window's picture is on the screen.

use mcsapi_canvas::{Pos2, Rect, Vec2};
use smithay_gpui::WindowId;

/// A part of a window's picture on the screen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) window: WindowId,
    /// Where the part is painted.
    pub(super) rect: Rect,
    /// Which part it is, from 0 to 1.
    pub(super) uv: Rect,
    /// What is seen of it.
    pub(super) seen: Rect,
}

impl Place {
    /// Where on the screen the box `part` of the picture is seen.
    pub(super) fn show(&self, part: Rect) -> Option<Rect> {
        let part = part.intersect(self.uv);
        let zoom = |at: Pos2| {
            let (from, scale) = (at - self.uv.min, (self.rect.size(), self.uv.size()));
            let across = from.x * scale.0.x / scale.1.x;
            self.rect.min + Vec2::new(across, from.y * scale.0.y / scale.1.y)
        };
        let seen = Rect::from_min_max(zoom(part.min), zoom(part.max)).intersect(self.seen);
        (part.is_positive() && seen.is_positive()).then_some(seen)
    }
}
