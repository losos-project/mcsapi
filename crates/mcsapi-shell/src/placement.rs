//! Where windows are drawn.

use mcsapi::{Geometry, WindowId};
use mcsapi_nearest::Nearest;

use crate::Edge;

mod extent;
mod fullscreen;

pub use extent::Extent;

/// Where a window is drawn this frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placement {
    /// The window.
    pub window: WindowId,
    /// Full frame, including any server-side decoration.
    pub frame: Geometry,
    /// Area for the window content: toplevels get this size and are cut to it.
    pub client: Geometry,
    /// Whether the window has keyboard focus.
    pub focused: bool,
    /// Edges that touch a neighbour or the screen edge; clients square their
    /// corners and drop shadows there.
    pub tiled: Edges,
    /// How much of its display the window was given.
    pub extent: Extent,
    /// Drawn somewhere else, or faded, while the shell animates it; `None`
    /// draws it at `frame`.
    pub motion: Option<Motion>,
    /// Whether the client may keep the session awake through this window
    /// (`zwp_idle_inhibit_v1`), as a video does. A shell says no for a
    /// client that must not hold off the screen lock.
    pub keeps_awake: bool,
}

impl Placement {
    /// A tiled placement without decorations: content fills the frame.
    #[must_use]
    pub fn undecorated(window: WindowId, frame: Geometry, focused: bool) -> Self {
        Self {
            window,
            frame,
            client: frame,
            focused,
            tiled: Edges::ALL,
            extent: Extent::Usual,
            motion: None,
            keeps_awake: true,
        }
    }

    /// Whether the shell refuses to stay awake for `window`.
    #[must_use]
    pub fn may_sleep(placements: &[Self], window: Option<WindowId>) -> bool {
        placements
            .iter()
            .any(|p| Some(p.window) == window && !p.keeps_awake)
    }
}

/// How a shell is animating a window this frame. Only the drawing moves:
/// the client stays configured to [`Placement::client`] and input follows
/// [`Placement::frame`], so a motion should be short (an opening window
/// growing in, a retiled one gliding to its new tile).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Motion {
    /// Where the frame is drawn. The decoration and content are stretched
    /// from [`Placement::frame`] to it.
    pub shown: Geometry,
    /// From 0 (not drawn) to 255 (opaque).
    pub opacity: u8,
}

impl Motion {
    /// Where a point of `frame` is drawn.
    #[must_use]
    pub fn map(&self, frame: Geometry, (x, y): (f32, f32)) -> (f32, f32) {
        let (sx, sy) = self.stretch(frame);
        let [to_x, to_y] = [self.shown.loc.x, self.shown.loc.y].map(Nearest::<f32>::nearest);
        let [from_x, from_y] = [frame.loc.x, frame.loc.y].map(Nearest::<f32>::nearest);
        (to_x + (x - from_x) * sx, to_y + (y - from_y) * sy)
    }

    /// How much `frame` is stretched across, and down.
    #[must_use]
    pub fn stretch(&self, frame: Geometry) -> (f32, f32) {
        let [to_w, to_h] = [self.shown.size.w, self.shown.size.h].map(Nearest::<f32>::nearest);
        let [from_w, from_h] =
            [frame.size.w.max(1), frame.size.h.max(1)].map(Nearest::<f32>::nearest);
        (to_w / from_w, to_h / from_h)
    }
}

/// A set of window edges.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Edges(u8);

impl Edges {
    /// No edges (a floating window).
    pub const NONE: Self = Self(0);
    /// All edges (a tiled window).
    pub const ALL: Self = Self::NONE
        .with(Edge::Left)
        .with(Edge::Right)
        .with(Edge::Top)
        .with(Edge::Bottom);

    /// These edges, and `edge` too.
    #[must_use]
    pub const fn with(self, edge: Edge) -> Self {
        Self(self.0 | (1 << edge as u8))
    }

    /// Whether `edge` is one of them.
    #[must_use]
    pub const fn has(self, edge: Edge) -> bool {
        self.0 & (1 << edge as u8) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_are_told_apart() {
        let edges = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];
        for edge in edges {
            let only = Edges::NONE.with(edge);
            assert!(
                edges
                    .iter()
                    .all(|&other| only.has(other) == (other == edge))
            );
            assert!(Edges::ALL.has(edge) && !Edges::NONE.has(edge));
        }
    }

    #[test]
    fn only_a_refused_window_lets_the_session_sleep() {
        let frame = Geometry::new((0, 0).into(), (10, 10).into());
        let [video, guest] = [1, 2].map(|id| WindowId::new(id).unwrap());
        let placements = [
            Placement::undecorated(video, frame, true),
            Placement {
                keeps_awake: false,
                ..Placement::undecorated(guest, frame, false)
            },
        ];
        assert!(!Placement::may_sleep(&placements, Some(video)));
        assert!(Placement::may_sleep(&placements, Some(guest)));
        assert!(!Placement::may_sleep(&placements, None));
    }
}
