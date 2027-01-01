//! Fields to type in and their labels.

use gpui::{Context, Div, ParentElement, Styled, Window, div};
use mcsapi_components_gpui::{Checkbox, Input, Label, Measure, Textarea, Tokens};

use super::{GalleryView, any, row, rows};

pub(super) fn input(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let revealed = !view.password.read(cx).is_masked();
    rows([
        row(t, "Placeholder", [any(Input::new(&view.name).width(240.0))]),
        row(
            t,
            "Password",
            [
                any(Input::new(&view.password).width(240.0)),
                any(Checkbox::new("reveal", revealed)
                    .label("Show")
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.password
                            .update(cx, |input, cx| input.set_masked(!*on, cx));
                    }))),
            ],
        ),
        row(
            t,
            "Disabled",
            [any(Input::new(&view.read_only).width(240.0))],
        ),
    ])
}

pub(super) fn textarea(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Placeholder",
            [any(Textarea::new(&view.message).rows(3))],
        ),
        row(
            t,
            "Disabled",
            [any(Textarea::new(&view.read_only_area).rows(2))],
        ),
    ])
}

pub(super) fn label(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([row(
        t,
        "With a field",
        [any(div()
            .flex()
            .flex_col()
            .gap(Measure::space(6.0))
            .child(Label::new("Email"))
            .child(Input::new(&view.email).width(240.0)))],
    )])
}
