//! Input an agent injects.

use crate::{Keysym, Modifiers};

/// A mouse button.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MouseButton {
    /// Left (primary).
    Left,
    /// Right (secondary).
    Right,
    /// Middle.
    Middle,
}

/// Input injected with [`crate::Command::Input`], for agents and automation. It
/// takes the same path as real input, so shell shortcuts, the chrome and
/// clients all see it, and the shell is told it is synthetic first.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Input {
    /// Move the pointer to a logical, output-relative position.
    Move {
        /// X.
        x: i32,
        /// Y.
        y: i32,
    },
    /// Press or release a button where the pointer is.
    Button {
        /// Which button.
        button: MouseButton,
        /// Press or release.
        pressed: bool,
    },
    /// Move there, then press and release.
    Click {
        /// X.
        x: i32,
        /// Y.
        y: i32,
        /// Which button.
        button: MouseButton,
    },
    /// Scroll where the pointer is, in logical pixels (positive is down
    /// and right).
    Scroll {
        /// Horizontal.
        dx: i32,
        /// Vertical.
        dy: i32,
    },
    /// Press and release a key with modifiers held, for example
    /// `Keysym::s` with `ctrl`.
    Key {
        /// The key, without modifiers applied.
        sym: Keysym,
        /// Modifiers to hold around it.
        mods: Modifiers,
    },
    /// Type text. Characters the keyboard layout has are typed as key
    /// presses; others reach the chrome directly and
    /// are skipped for Wayland clients.
    Text(String),
}
