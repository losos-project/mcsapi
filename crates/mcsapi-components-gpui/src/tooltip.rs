//! Tooltips.

use gpui::{
    Div, ElementId, IntoElement, ParentElement, SharedString, Stateful, Styled, div, prelude::*,
};

/// Wraps `child` so Zed's [`ui::Tooltip`] with `text` shows while it is
/// hovered. `id` must be unique among its siblings.
pub fn tooltip(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    child: impl IntoElement,
) -> Stateful<Div> {
    let text = text.into();
    div().id(id).flex_none().child(child).tooltip(move |_, cx| {
        crate::tokens::ensure_installed(cx);
        ui::Tooltip::simple(text.clone(), cx)
    })
}
