//! Buttons, badges and keys.

use gpui::{Context, Div, SharedString, Window};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Kbd, Tokens, toast,
};

use super::{GalleryView, any, row, rows};

const VARIANTS: [(ButtonVariant, &str); 6] = [
    (ButtonVariant::Default, "Default"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Destructive, "Destructive"),
    (ButtonVariant::Outline, "Outline"),
    (ButtonVariant::Ghost, "Ghost"),
    (ButtonVariant::Link, "Link"),
];

pub(super) fn button(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Variants",
            VARIANTS.map(|(variant, name)| {
                any(Button::new(name)
                    .variant(variant)
                    .on_click(move |_, _, cx| toast(cx, format!("{name} button clicked"), None)))
            }),
        ),
        row(
            t,
            "Sizes",
            [
                any(Button::new("Small").size(ButtonSize::Sm)),
                any(Button::new("Default")),
                any(Button::new("Large").size(ButtonSize::Lg)),
                any(Button::new("+")
                    .size(ButtonSize::Icon)
                    .variant(ButtonVariant::Outline)),
            ],
        ),
        row(
            t,
            "Disabled",
            VARIANTS.map(|(variant, name)| {
                any(Button::new(name)
                    .id(SharedString::from(format!("disabled-{name}")))
                    .variant(variant)
                    .enabled(false))
            }),
        ),
    ])
}

pub(super) fn badge(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Variants",
            [
                any(Badge::new("Default")),
                any(Badge::new("Secondary").variant(BadgeVariant::Secondary)),
                any(Badge::new("Destructive").variant(BadgeVariant::Destructive)),
                any(Badge::new("Outline").variant(BadgeVariant::Outline)),
            ],
        ),
        row(
            t,
            "In context",
            [
                any("Inbox"),
                any(Badge::new("12")),
                any("Build"),
                any(Badge::new("failing").variant(BadgeVariant::Destructive)),
            ],
        ),
    ])
}

pub(super) fn kbd(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Keys",
            ["Esc", "Tab", "Enter", "Space", "←", "→"].map(|key| any(Kbd::new(key))),
        ),
        row(
            t,
            "Shortcut",
            [
                any(Kbd::new("Super")),
                any("+"),
                any(Kbd::new("Shift")),
                any("+"),
                any(Kbd::new("Q")),
            ],
        ),
    ])
}
