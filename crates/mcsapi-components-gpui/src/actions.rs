//! Buttons and toggles.

use gpui::{
    ClickEvent, Div, ElementId, Stateful, StatefulInteractiveElement, Styled, div, prelude::*,
};

use crate::{Handler, Tokens};

mod button;
mod toggle;

pub use self::{
    button::Button,
    toggle::{Toggle, ToggleGroup},
};
pub use mcsapi_ui::controls::{ButtonSize, ButtonVariant};

/// A focusable, clickable box that shows the focus ring and reports clicks,
/// or a dimmed inert box when `disabled`.
pub(crate) fn pressable(
    id: ElementId,
    disabled: bool,
    on_click: Option<Handler<ClickEvent>>,
    tokens: &Tokens,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center();
    if disabled {
        return base.opacity(0.5);
    }
    let ring = tokens.ring;
    let base = base
        // Tab stops here, not only the pointer.
        .tab_index(0)
        .cursor_pointer()
        .focus(move |style| style.border_color(ring));
    match on_click {
        Some(handler) => base.on_click(move |event, window, cx| handler(event, window, cx)),
        None => base,
    }
}
