//! Tooltips and toasts.

use gpui::{Context, Div, Window};
use mcsapi_components_gpui::{Button, ButtonVariant, Tokens, toast, toasts, tooltip, typography};

use super::{GalleryView, any, row, rows};

pub(super) fn tooltips(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([row(
        t,
        "Hover these",
        [
            any(tooltip(
                "library",
                "Add to library",
                Button::new("Hover").variant(ButtonVariant::Outline),
            )),
            any(tooltip(
                "any",
                "Tooltips wrap any element.",
                Button::new("?").variant(ButtonVariant::Ghost),
            )),
        ],
    )])
}

pub(super) fn toast_demo(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let queued = toasts(cx).len();
    rows([
        row(
            t,
            "Show",
            [
                any(Button::new("Title only")
                    .variant(ButtonVariant::Outline)
                    .on_click(|_, _, cx| toast(cx, "Event has been created", None))),
                any(Button::new("With description")
                    .variant(ButtonVariant::Outline)
                    .on_click(|_, _, cx| {
                        toast(
                            cx,
                            "Event has been created",
                            Some("Sunday, December 03, 2023 at 9:00 AM".into()),
                        );
                    })),
            ],
        ),
        row(
            t,
            "Queued",
            [any(typography::muted(
                t,
                format!("{queued} showing; click one to dismiss it."),
            ))],
        ),
    ])
}
