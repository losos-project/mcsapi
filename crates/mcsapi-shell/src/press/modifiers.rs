//! The modifier keys held with another key.

use smithay::input::keyboard::ModifiersState;

/// A modifier key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Modifier {
    /// Super (logo) key.
    Logo = 1,
    /// Shift.
    Shift = 2,
    /// Control.
    Control = 4,
    /// Alt.
    Alt = 8,
}

/// Which modifier keys are held.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Modifiers(u8);

impl Modifiers {
    /// These modifiers, and `modifier` too.
    #[must_use]
    pub const fn with(self, modifier: Modifier) -> Self {
        Self(self.0 | modifier as u8)
    }

    /// Whether `modifier` is held.
    #[must_use]
    pub const fn holds(self, modifier: Modifier) -> bool {
        self.0 & modifier as u8 != 0
    }
}

impl From<&ModifiersState> for Modifiers {
    fn from(state: &ModifiersState) -> Self {
        [
            (state.logo, Modifier::Logo),
            (state.shift, Modifier::Shift),
            (state.ctrl, Modifier::Control),
            (state.alt, Modifier::Alt),
        ]
        .into_iter()
        .filter(|(held, _)| *held)
        .fold(Self::default(), |mods, (_, modifier)| mods.with(modifier))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_keyboard_holds_is_held() {
        let state = ModifiersState {
            logo: true,
            alt: true,
            caps_lock: true,
            ..ModifiersState::default()
        };
        let held = Modifiers::default()
            .with(Modifier::Alt)
            .with(Modifier::Logo);
        assert_eq!(Modifiers::from(&state), held);
        assert!(held.holds(Modifier::Logo) && !held.holds(Modifier::Control));
    }
}
