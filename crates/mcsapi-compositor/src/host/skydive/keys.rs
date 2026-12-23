//! The keyboard as a GPUI window takes it.

use smithay_gpui::{Input, Modifier, Mods};

use crate::{KeyInput, Keysym};

impl KeyInput {
    /// What the key is to a GPUI window: the modifiers held, and the key
    /// itself when GPUI has a name for it.
    #[must_use]
    pub fn gpui_inputs(&self) -> Vec<Input> {
        let key = self.gpui_name().map(|key| Input::Key {
            key,
            text: self.text.map(String::from),
            pressed: self.pressed,
            repeat: false,
        });
        std::iter::once(Input::Modifiers(self.gpui_mods()))
            .chain(key)
            .collect()
    }

    fn gpui_name(&self) -> Option<String> {
        let name = match self.sym {
            Keysym::Return | Keysym::KP_Enter => "enter",
            Keysym::Escape => "escape",
            Keysym::Tab | Keysym::ISO_Left_Tab => "tab",
            Keysym::BackSpace => "backspace",
            Keysym::Delete | Keysym::KP_Delete => "delete",
            Keysym::Left | Keysym::KP_Left => "left",
            Keysym::Right | Keysym::KP_Right => "right",
            Keysym::Up | Keysym::KP_Up => "up",
            Keysym::Down | Keysym::KP_Down => "down",
            Keysym::Home | Keysym::KP_Home => "home",
            Keysym::End | Keysym::KP_End => "end",
            Keysym::space => "space",
            sym => return sym.key_char().map(|c| c.to_lowercase().collect()),
        };
        Some(name.to_owned())
    }

    fn gpui_mods(&self) -> Mods {
        [
            (self.mods.ctrl, Modifier::Control),
            (self.mods.alt, Modifier::Alt),
            (self.mods.shift, Modifier::Shift),
            (self.mods.logo, Modifier::Logo),
        ]
        .into_iter()
        .filter(|(held, _)| *held)
        .fold(Mods::default(), |mods, (_, modifier)| mods.with(modifier))
    }
}

#[cfg(test)]
mod tests {
    use smithay_gpui::{Input, Modifier, Mods};

    use crate::{KeyInput, Keysym, Modifiers};

    #[test]
    fn a_capital_is_its_key_with_shift_and_the_text_it_types() {
        let key = KeyInput {
            sym: Keysym::a,
            text: Some('A'),
            pressed: true,
            mods: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        };
        assert_eq!(
            key.gpui_inputs(),
            [
                Input::Modifiers(Mods::default().with(Modifier::Shift)),
                Input::Key {
                    key: "a".to_owned(),
                    text: Some("A".to_owned()),
                    pressed: true,
                    repeat: false,
                },
            ]
        );
    }
}
