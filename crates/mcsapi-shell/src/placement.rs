//! Where windows are drawn.

use mcsapi::{Geometry, WindowId};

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
    /// Whether the window is maximized.
    pub maximized: bool,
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
            maximized: false,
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
        (
            self.shown.loc.x as f32 + (x - frame.loc.x as f32) * sx,
            self.shown.loc.y as f32 + (y - frame.loc.y as f32) * sy,
        )
    }

    /// How much `frame` is stretched across, and down.
    #[must_use]
    pub fn stretch(&self, frame: Geometry) -> (f32, f32) {
        (
            self.shown.size.w as f32 / frame.size.w.max(1) as f32,
            self.shown.size.h as f32 / frame.size.h.max(1) as f32,
        )
    }
}

/// A set of window edges.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Edges {
    /// Left edge.
    pub left: bool,
    /// Right edge.
    pub right: bool,
    /// Top edge.
    pub top: bool,
    /// Bottom edge.
    pub bottom: bool,
}

impl Edges {
    /// No edges (a floating window).
    pub const NONE: Self = Self {
        left: false,
        right: false,
        top: false,
        bottom: false,
    };
    /// All edges (a tiled window).
    pub const ALL: Self = Self {
        left: true,
        right: true,
        top: true,
        bottom: true,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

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
