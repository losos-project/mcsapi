//! Draws the modifier keys of a keystroke, in the way each platform writes them.

use gpui::{AnyElement, IntoElement, Modifiers};

use super::{Key, KeyBindingStyle, KeyIcon, key::LabelKey};
use crate::{IconName, PlatformStyle, prelude::*};

pub fn render_modifiers(
    modifiers: &Modifiers,
    platform_style: PlatformStyle,
    color: Option<Color>,
    size: Option<AbsoluteLength>,
    trailing_separator: bool,
) -> impl Iterator<Item = AnyElement> {
    render_modifiers_with_style(
        modifiers,
        platform_style,
        color,
        size,
        trailing_separator,
        KeyBindingStyle::Default,
    )
}

pub(super) fn render_modifiers_with_style(
    modifiers: &Modifiers,
    platform_style: PlatformStyle,
    color: Option<Color>,
    size: Option<AbsoluteLength>,
    trailing_separator: bool,
    style: KeyBindingStyle,
) -> impl Iterator<Item = AnyElement> {
    #[derive(Clone)]
    enum KeyOrIcon {
        Key(&'static str),
        Plus,
        Icon(IconName),
    }

    struct Modifier {
        enabled: bool,
        mac: KeyOrIcon,
        linux: KeyOrIcon,
        windows: KeyOrIcon,
    }

    let mac_modifier = |icon, label| match style {
        KeyBindingStyle::Default => KeyOrIcon::Icon(icon),
        KeyBindingStyle::Label => KeyOrIcon::Key(label),
    };

    let table = {
        use KeyOrIcon::Key;

        [
            Modifier {
                enabled: modifiers.function,
                mac: mac_modifier(IconName::Control, "Fn"),
                linux: Key("Fn"),
                windows: Key("Fn"),
            },
            Modifier {
                enabled: modifiers.control,
                mac: mac_modifier(IconName::Control, "⌃"),
                linux: Key("Ctrl"),
                windows: Key("Ctrl"),
            },
            Modifier {
                enabled: modifiers.alt,
                mac: mac_modifier(IconName::Option, "⌥"),
                linux: Key("Alt"),
                windows: Key("Alt"),
            },
            Modifier {
                enabled: modifiers.platform,
                mac: mac_modifier(IconName::Command, "⌘"),
                linux: Key("Super"),
                windows: Key("Win"),
            },
            Modifier {
                enabled: modifiers.shift,
                mac: mac_modifier(IconName::Shift, "⇧"),
                linux: Key("Shift"),
                windows: Key("Shift"),
            },
        ]
    };

    let filtered = table
        .into_iter()
        .filter(|modifier| modifier.enabled)
        .collect::<Vec<_>>();

    let platform_keys = filtered
        .into_iter()
        .map(move |modifier| match platform_style {
            PlatformStyle::Mac => Some(modifier.mac),
            PlatformStyle::Linux => Some(modifier.linux),
            PlatformStyle::Windows => Some(modifier.windows),
        });

    let separator = match platform_style {
        PlatformStyle::Mac => None,
        PlatformStyle::Linux => Some(KeyOrIcon::Plus),
        PlatformStyle::Windows => Some(KeyOrIcon::Plus),
    };

    let platform_keys = itertools::intersperse(platform_keys, separator.clone());

    platform_keys
        .chain(if modifiers.modified() && trailing_separator {
            Some(separator)
        } else {
            None
        })
        .flatten()
        .map(move |key_or_icon| match key_or_icon {
            KeyOrIcon::Key(key) => match style {
                KeyBindingStyle::Default => Key::new(key, color).size(size).into_any_element(),
                KeyBindingStyle::Label => LabelKey::new(key, color).size(size).into_any_element(),
            },
            KeyOrIcon::Icon(icon) => KeyIcon::new(icon, color).size(size).into_any_element(),
            KeyOrIcon::Plus => match style {
                KeyBindingStyle::Default => "+".into_any_element(),
                KeyBindingStyle::Label => LabelKey::new("+", color).size(size).into_any_element(),
            },
        })
}
