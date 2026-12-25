//! What a runtime client's windows are, and where that puts them.

use mcsapi::Geometry;

/// An edge of the output.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Edge {
    /// Top.
    Top,
    /// Bottom.
    Bottom,
    /// Left.
    Left,
    /// Right.
    Right,
}

/// How a runtime client's windows sit on the output.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Role {
    /// An ordinary window: given to the shell, tiled, decorated and focused
    /// like any Wayland client.
    App,
    /// A bar along `edge`, the full length of the output and `size` logical
    /// pixels thick, above windows. Its strip is reserved
    /// ([`crate::Shell::set_reserved`]). With `keyboard`, clicking it gives it
    /// the keyboard until a click elsewhere, for search fields; without, it
    /// never has keyboard focus.
    Panel {
        /// The edge it is attached to.
        edge: Edge,
        /// Thickness in logical pixels.
        size: i32,
        /// Whether a click gives it the keyboard.
        keyboard: bool,
    },
    /// The whole output, above everything including the shell's chrome, with
    /// every key and pointer event while it is mapped: launchers, palettes,
    /// on-screen displays. It should draw a translucent background itself.
    Overlay,
}

impl Role {
    /// The value of `MCSAPI_ROLE` given to the client.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Panel { .. } => "panel",
            Self::Overlay => "overlay",
        }
    }

    /// Where a window with this role goes on an output of `size`; `None` for
    /// [`Role::App`], which the shell places.
    #[must_use]
    pub fn geometry(self, size: (i32, i32)) -> Option<Geometry> {
        let (w, h) = size;
        let rect = |x, y, w: i32, h: i32| Geometry::new((x, y).into(), (w.max(1), h.max(1)).into());
        match self {
            Self::App => None,
            Self::Overlay => Some(rect(0, 0, w, h)),
            Self::Panel { edge, size, .. } => {
                let size = size.clamp(
                    1,
                    match edge {
                        Edge::Top | Edge::Bottom => h.max(1),
                        Edge::Left | Edge::Right => w.max(1),
                    },
                );
                Some(match edge {
                    Edge::Top => rect(0, 0, w, size),
                    Edge::Bottom => rect(0, h - size, w, size),
                    Edge::Left => rect(0, 0, size, h),
                    Edge::Right => rect(w - size, 0, size, h),
                })
            }
        }
    }
}
