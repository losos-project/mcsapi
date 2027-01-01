//! Tooltips and toasts.

use gpui::{Context, Div, Styled, Window, px, svg};
use mcsapi_components_gpui::{
    Button, ButtonVariant, Osd, OsdHost, Tokens, toast, toasts, tooltip, typography,
};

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

pub(super) fn osd_demo(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    let ink = t.foreground;
    let icon = move |path| svg().path(path).flex_none().size(px(20.0)).text_color(ink);
    let layout = move || Osd::new("Slovak (QWERTY)").icon(icon("icons/keyboard.svg"));
    let volume = move || {
        let icon = icon("icons/audio_on.svg");
        Osd::new("Volume").icon(icon).level(0.45)
    };
    let show = |name| Button::new(name).variant(ButtonVariant::Outline);
    rows([
        row(t, "Card", [any(layout()), any(volume())]),
        row(
            t,
            "Show",
            [
                any(show("Keyboard layout")
                    .on_click(move |_, _, cx| OsdHost::show(cx, move |_| layout()))),
                any(show("Volume").on_click(move |_, _, cx| OsdHost::show(cx, move |_| volume()))),
            ],
        ),
    ])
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
