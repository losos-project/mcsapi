//! Presses and keys offered to the shell, and who gets them.

use crate::Keysym;

#[cfg(feature = "gpui")]
mod gpui;

/// What a primary-button press handled by [`Shell::pointer_down`](crate::Shell::pointer_down) did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Press {
    /// Forward the press (and the drag that follows) to the window content.
    Client,
    /// The shell took it, for example a title-bar button or a window drag;
    /// motion goes to [`Shell::pointer_motion`](crate::Shell::pointer_motion) until release.
    Handled,
}

/// Modifier state.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Modifiers {
    /// Super (logo) key.
    pub logo: bool,
    /// Shift.
    pub shift: bool,
    /// Control.
    pub ctrl: bool,
    /// Alt.
    pub alt: bool,
}

/// A key press or release, offered to [`Shell::key`](crate::Shell::key) before anyone else.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyInput {
    /// The keysym without modifiers applied (layout-independent shortcuts).
    pub sym: Keysym,
    /// The text the key produces with the current modifiers, if any.
    pub text: Option<char>,
    /// Press or release.
    pub pressed: bool,
    /// Modifiers held.
    pub mods: Modifiers,
}

/// Who receives a key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyRoute {
    /// The shell consumed it (a shortcut).
    Consume,
    /// The chrome, which reads it from [`Shell::key`](crate::Shell::key) (for example for a
    /// search field). What a key pastes comes as
    /// [`canvas::Event::Pasted`](mcsapi_canvas::Event::Pasted).
    Chrome,
    /// The focused window.
    Client,
}

impl KeyInput {
    /// Whether it is the press that pastes: Ctrl+V, Shift+Insert or a key
    /// of its own.
    #[must_use]
    pub fn pastes(&self) -> bool {
        let mods = self.mods;
        let (ctrl, shift) = (mods.ctrl && !mods.alt, mods.shift && !mods.alt);
        self.pressed
            && match self.sym {
                Keysym::v | Keysym::V => ctrl && !shift,
                Keysym::Insert => shift && !ctrl,
                Keysym::XF86_Paste => true,
                _ => false,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_v_and_shift_insert_paste() {
        let key = |sym, ctrl, shift| KeyInput {
            sym,
            text: None,
            pressed: true,
            mods: Modifiers {
                ctrl,
                shift,
                ..Default::default()
            },
        };
        assert!(key(Keysym::v, true, false).pastes());
        assert!(key(Keysym::Insert, false, true).pastes());
        assert!(!key(Keysym::v, false, false).pastes());
        // A terminal's own, which it keeps.
        assert!(!key(Keysym::V, true, true).pastes());
        let released = KeyInput {
            pressed: false,
            ..key(Keysym::v, true, false)
        };
        assert!(!released.pastes());
    }
}
