//! Progress, spinners and placeholders.

use gpui::{Context, Div, ParentElement, Styled, Window, div};
use mcsapi_components_gpui::{Button, Measure, Progress, Skeleton, Spinner, Tokens};

use super::{GalleryView, any, row, rows};

pub(super) fn progress(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([0.0f32, 0.33, 0.66, 1.0].map(|value| {
        row(
            t,
            format!("{:.0}%", value * 100.0),
            [any(Progress::new(value).width(320.0))],
        )
    }))
}

pub(super) fn spinner(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Sizes",
            [12.0, 16.0, 24.0, 32.0].map(|size| any(Spinner::new().size(size))),
        ),
        row(
            t,
            "In a button",
            [
                any(Spinner::new()),
                any(Button::new("Please wait").enabled(false)),
            ],
        ),
    ])
}

pub(super) fn skeleton(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Profile",
            [
                any(Skeleton::circle(48.0)),
                any(div()
                    .flex()
                    .flex_col()
                    .gap(Measure::space(8.0))
                    .child(Skeleton::new(240.0, 16.0))
                    .child(Skeleton::new(180.0, 16.0))),
            ],
        ),
        row(
            t,
            "Card",
            [any(div()
                .flex()
                .flex_col()
                .gap(Measure::space(8.0))
                .child(Skeleton::new(280.0, 120.0))
                .child(Skeleton::new(280.0, 16.0))
                .child(Skeleton::new(200.0, 16.0)))],
        ),
    ])
}
