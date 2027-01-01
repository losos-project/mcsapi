//! Avatars, separators and boxes of a fixed ratio.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{AspectRatio, Avatar, Measure, Separator, Tokens, typography};

use super::{GalleryView, any, row, rows};

pub(super) fn avatar(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Initials",
            ["Matus", "Ada Lovelace", "Grace Brewster Hopper", ""]
                .map(|name| any(Avatar::new(name))),
        ),
        row(
            t,
            "Sizes",
            [24.0, 32.0, 40.0, 56.0].map(|size| any(Avatar::new("Linus Torvalds").size(size))),
        ),
    ])
}

pub(super) fn separator(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Horizontal",
            [any(div()
                .w(px(320.0))
                .flex()
                .flex_col()
                .gap(Measure::space(6.0))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Radix Primitives"),
                )
                .child(typography::muted(t, "An open-source UI component library."))
                .child(Separator::horizontal()))],
        ),
        row(
            t,
            "Vertical",
            [any(div()
                .flex()
                .h(px(20.0))
                .gap(Measure::space(12.0))
                .child("Blog")
                .child(Separator::vertical())
                .child("Docs")
                .child(Separator::vertical())
                .child("Source"))],
        ),
    ])
}

pub(super) fn aspect_ratio(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows(
        [("16 : 9", 16.0 / 9.0), ("1 : 1", 1.0)].map(|(caption, ratio)| {
            row(
                t,
                caption,
                [any(AspectRatio::new(ratio).width(240.0).child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(t.radius)
                        .bg(t.muted)
                        .text_color(t.muted_foreground)
                        .child(caption),
                ))],
            )
        }),
    )
}
