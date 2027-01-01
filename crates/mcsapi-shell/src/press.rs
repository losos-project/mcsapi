//! Presses and keys offered to the shell, and who gets them.

use crate::Keysym;

#[cfg(feature = "gpui")]
mod gpui;
mod modifiers;

pub use modifiers::{Modifier, Modifiers};

/// What a primary-button press handled by [`Shell::pointer_down`](crate::Shell::pointer_down) did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Press {
    /// Forward the press (and the drag that follows) to the window content.
    Client,
    /// The shell took it, for example a title-bar button or a window drag;
    /// motion goes to [`Shell::pointer_motion`](crate::Shell::pointer_motion) until release.
    Handled,
}

/// What happens to a press that [`Shell::hold_press`](crate::Shell::hold_press) was asked about.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Hold {
    /// Whoever it is on gets it, with the motion since.
    #[default]
    Give,
    /// Nobody gets it yet. Let go now, it is a click where it began.
    Wait,
    /// The shell has it: [`Shell::pointer_motion`](crate::Shell::pointer_motion) and
    /// [`Shell::pointer_up`](crate::Shell::pointer_up) follow.
    Take,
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
        let holds = |modifier| self.mods.holds(modifier) && !self.mods.holds(Modifier::Alt);
        let (ctrl, shift) = (holds(Modifier::Control), holds(Modifier::Shift));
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
        let none = Modifiers::default();
        let (ctrl, shift) = (none.with(Modifier::Control), none.with(Modifier::Shift));
        let key = |sym, mods| KeyInput {
            sym,
            text: None,
            pressed: true,
            mods,
        };
        assert!(key(Keysym::v, ctrl).pastes());
        assert!(key(Keysym::Insert, shift).pastes());
        assert!(!key(Keysym::v, none).pastes());
        assert!(!key(Keysym::v, ctrl.with(Modifier::Alt)).pastes());
        // A terminal's own, which it keeps.
        assert!(!key(Keysym::V, ctrl.with(Modifier::Shift)).pastes());
        let released = KeyInput {
            pressed: false,
            ..key(Keysym::v, ctrl)
        };
        assert!(!released.pastes());
    }
}
