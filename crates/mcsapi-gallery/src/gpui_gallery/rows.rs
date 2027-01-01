//! The labelled rows a specimen is laid out in.

use gpui::{AnyElement, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use mcsapi_components_gpui::{Measure, Tokens};

/// One labeled row of a specimen: a muted caption, then the items.
pub(super) fn row(
    t: &Tokens,
    caption: impl Into<SharedString>,
    items: impl IntoIterator<Item = AnyElement>,
) -> Div {
    div()
        .flex()
        .items_start()
        .gap(Measure::space(8.0))
        .child(
            div()
                .flex_none()
                .w(px(120.0))
                .min_h(Measure::control(36.0))
                .flex()
                .items_center()
                .text_size(Measure::text(12.0))
                .text_color(t.muted_foreground)
                .child(caption.into()),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .flex_wrap()
                .items_center()
                .gap(Measure::space(8.0))
                .min_h(Measure::control(36.0))
                .children(items),
        )
}

pub(super) fn rows(items: impl IntoIterator<Item = Div>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(Measure::space(8.0))
        .children(items)
}

pub(super) fn any(element: impl IntoElement) -> AnyElement {
    element.into_any_element()
}
