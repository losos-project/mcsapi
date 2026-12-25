//! Key bindings as plain text, such as `Ctrl-S`.

use gpui::{Action, App, KeybindingKeystroke, Keystroke, Modifiers, Window};
use itertools::Itertools;

use super::KeyBinding;
use crate::{PlatformStyle, utils::capitalize};

/// Returns a textual representation of the key binding for the given [`Action`].
pub fn text_for_action(action: &dyn Action, window: &Window, cx: &App) -> Option<String> {
    let key_binding = window.highest_precedence_binding_for_action(action)?;
    Some(text_for_keybinding_keystrokes(key_binding.keystrokes(), cx))
}

pub fn text_for_keystrokes(keystrokes: &[Keystroke], cx: &App) -> String {
    let platform_style = PlatformStyle::platform();
    let vim_enabled = KeyBinding::is_vim_mode(cx);
    keystrokes
        .iter()
        .map(|keystroke| {
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                platform_style,
                vim_enabled,
            )
        })
        .join(" ")
}

pub fn text_for_keybinding_keystrokes(keystrokes: &[KeybindingKeystroke], cx: &App) -> String {
    let platform_style = PlatformStyle::platform();
    let vim_enabled = KeyBinding::is_vim_mode(cx);
    keystrokes
        .iter()
        .map(|keystroke| {
            keystroke_text(
                keystroke.modifiers(),
                keystroke.key(),
                platform_style,
                vim_enabled,
            )
        })
        .join(" ")
}

pub fn text_for_keystroke(modifiers: &Modifiers, key: &str, cx: &App) -> String {
    let platform_style = PlatformStyle::platform();
    keystroke_text(modifiers, key, platform_style, KeyBinding::is_vim_mode(cx))
}

/// Returns a textual representation of the given [`Keystroke`].
pub(super) fn keystroke_text(
    modifiers: &Modifiers,
    key: &str,
    platform_style: PlatformStyle,
    vim_mode: bool,
) -> String {
    let mut text = String::new();
    let delimiter = '-';

    if modifiers.function {
        match vim_mode {
            false => text.push_str("Fn"),
            true => text.push_str("fn"),
        }

        text.push(delimiter);
    }

    if modifiers.control {
        match (platform_style, vim_mode) {
            (PlatformStyle::Mac, false) => text.push_str("Control"),
            (PlatformStyle::Linux | PlatformStyle::Windows, false) => text.push_str("Ctrl"),
            (_, true) => text.push_str("ctrl"),
        }

        text.push(delimiter);
    }

    if modifiers.platform {
        match (platform_style, vim_mode) {
            (PlatformStyle::Mac, false) => text.push_str("Command"),
            (PlatformStyle::Mac, true) => text.push_str("cmd"),
            (PlatformStyle::Linux, false) => text.push_str("Super"),
            (PlatformStyle::Linux, true) => text.push_str("super"),
            (PlatformStyle::Windows, false) => text.push_str("Win"),
            (PlatformStyle::Windows, true) => text.push_str("win"),
        }

        text.push(delimiter);
    }

    if modifiers.alt {
        match (platform_style, vim_mode) {
            (PlatformStyle::Mac, false) => text.push_str("Option"),
            (PlatformStyle::Mac, true) => text.push_str("option"),
            (PlatformStyle::Linux | PlatformStyle::Windows, false) => text.push_str("Alt"),
            (_, true) => text.push_str("alt"),
        }

        text.push(delimiter);
    }

    if modifiers.shift {
        match (platform_style, vim_mode) {
            (_, false) => text.push_str("Shift"),
            (_, true) => text.push_str("shift"),
        }
        text.push(delimiter);
    }

    if vim_mode {
        text.push_str(key)
    } else {
        let key = match key {
            "pageup" => "PageUp",
            "pagedown" => "PageDown",
            key => &capitalize(key),
        };
        text.push_str(key);
    }

    text
}
