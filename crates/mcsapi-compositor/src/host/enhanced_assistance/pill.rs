//! Typing into the overlay's control pill, and fitting it to the output.

use std::collections::HashSet;

use super::super::Host;
#[cfg(feature = "gpui")]
use mcsapi_canvas::Vec2;
use mcsapi_shell::{KeyInput, Keysym, Modifier, Shell};
#[cfg(feature = "gpui")]
use smithay_gpui::{Input, Request};

/// What the person's pointer and keyboard do in the overlay.
#[derive(Default)]
pub(in crate::host) struct Pill {
    /// Whether their pointer is over one of its controls.
    pub(super) hovered: bool,
    /// Whether a button pressed on one is still down, as while they drag it.
    pub(super) pressed: bool,
    /// Whether what they type goes into it.
    typing: bool,
    /// Keys whose press it took, which owes it their release.
    held: HashSet<u32>,
    /// The output size its window was last given.
    #[cfg(feature = "gpui")]
    fitted: Option<Vec2>,
}

impl Pill {
    /// The person's pointer has nothing to do with it any more.
    pub(super) fn left(&mut self) {
        self.hovered = false;
        self.pressed = false;
    }

    /// Whether it takes `key`. Modifiers alone, and shortcuts with the logo
    /// key, stay the desktop's.
    fn takes(&mut self, key: &KeyInput, keycode: u32) -> bool {
        if !key.pressed {
            return self.held.remove(&keycode);
        }
        let takes = self.typing && !key.mods.holds(Modifier::Logo) && !key.sym.is_modifier_key();
        if takes {
            self.held.insert(keycode);
        }
        takes
    }
}

impl<S: Shell> Host<S> {
    /// Gives the overlay the person's keyboard, or takes it back.
    pub(super) fn enhanced_assistance_types(&mut self, typing: bool) {
        if self.enhanced_assistance.pill.typing == typing {
            return;
        }
        self.enhanced_assistance.pill.typing = typing;
        #[cfg(feature = "gpui")]
        self.ask_enhanced_assistance(|window| Request::Active {
            window,
            active: typing,
        });
    }

    /// Hands a key typed into the overlay to it; `true` if it took it. Enter
    /// and Escape give the keyboard back to the window below.
    pub(super) fn enhanced_assistance_typed(&mut self, key: &KeyInput, keycode: u32) -> bool {
        if self.routing.synthetic || !self.enhanced_assistance.pill.takes(key, keycode) {
            return false;
        }
        #[cfg(feature = "gpui")]
        for input in key.gpui_inputs() {
            self.send_to_enhanced_assistance(input);
        }
        let done = matches!(key.sym, Keysym::Return | Keysym::KP_Enter | Keysym::Escape);
        if key.pressed && done {
            self.enhanced_assistance_types(false);
        }
        true
    }

    #[cfg(feature = "gpui")]
    pub(super) fn send_to_enhanced_assistance(&self, input: Input) {
        self.ask_enhanced_assistance(|window| Request::Input { window, input });
    }

    #[cfg(feature = "gpui")]
    fn ask_enhanced_assistance(
        &self,
        request: impl FnOnce(smithay_gpui::WindowId) -> Request,
    ) -> bool {
        let layer = self.enhanced_assistance.overlay.as_ref();
        let Some((layer, window)) = layer.and_then(|l| Some((l, l.primary_window()?))) else {
            return false;
        };
        layer.send(request(window));
        true
    }

    /// Makes the overlay as large as the output, which may have changed
    /// since it opened.
    #[cfg(feature = "gpui")]
    pub(super) fn fit_enhanced_assistance(&mut self, output: Vec2) {
        let new = self.enhanced_assistance.pill.fitted != Some(output);
        if new
            && self.ask_enhanced_assistance(|window| Request::Resize {
                window,
                width: output.x,
                height: output.y,
                scale: 1.0,
            })
        {
            self.enhanced_assistance.pill.fitted = Some(output);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Pill;
    use mcsapi_shell::{KeyInput, Keysym, Modifier, Modifiers};

    fn key(sym: Keysym, pressed: bool, logo: bool) -> KeyInput {
        let none = Modifiers::default();
        KeyInput {
            sym,
            text: sym.key_char(),
            pressed,
            mods: if logo {
                none.with(Modifier::Logo)
            } else {
                none
            },
        }
    }

    #[test]
    fn it_takes_what_is_typed_only_while_it_has_the_keyboard() {
        let mut pill = Pill::default();
        assert!(!pill.takes(&key(Keysym::a, true, false), 38));
        pill.typing = true;
        assert!(pill.takes(&key(Keysym::a, true, false), 38));
        assert!(!pill.takes(&key(Keysym::l, true, true), 46), "a shortcut");
        assert!(!pill.takes(&key(Keysym::Shift_L, true, false), 50));
    }

    #[test]
    fn a_release_follows_its_press() {
        let mut pill = Pill {
            typing: true,
            ..Pill::default()
        };
        assert!(
            !pill.takes(&key(Keysym::b, false, false), 56),
            "not its own"
        );
        assert!(pill.takes(&key(Keysym::a, true, false), 38));
        pill.typing = false;
        assert!(pill.takes(&key(Keysym::a, false, false), 38));
        assert!(!pill.takes(&key(Keysym::a, false, false), 38), "only once");
    }
}
