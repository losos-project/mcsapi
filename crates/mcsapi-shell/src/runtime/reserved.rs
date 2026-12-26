//! The strips of the output that runtime panels cover.

use mcsapi::Geometry;

use super::{Edge, Role};

/// Strips of the output covered by runtime panels, in logical pixels.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Reserved {
    /// Along the top edge.
    pub top: i32,
    /// Along the bottom edge.
    pub bottom: i32,
    /// Along the left edge.
    pub left: i32,
    /// Along the right edge.
    pub right: i32,
}

impl Reserved {
    /// The strips mapped panels with these roles cover. Panels on one edge
    /// stack, so their sizes add up.
    pub fn of(roles: impl IntoIterator<Item = Role>) -> Self {
        let mut reserved = Self::default();
        for role in roles {
            if let Role::Panel { edge, size, .. } = role {
                let size = size.max(0);
                match edge {
                    Edge::Top => reserved.top += size,
                    Edge::Bottom => reserved.bottom += size,
                    Edge::Left => reserved.left += size,
                    Edge::Right => reserved.right += size,
                }
            }
        }
        reserved
    }

    /// `bounds` without the reserved strips.
    #[must_use]
    pub fn shrink(self, bounds: Geometry) -> Geometry {
        let mut g = bounds;
        g.loc.x += self.left;
        g.loc.y += self.top;
        g.size.w = (g.size.w - self.left - self.right).max(1);
        g.size.h = (g.size.h - self.top - self.bottom).max(1);
        g
    }
}
