//! shadcn's Breadcrumb.

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, IntoElement, ParentElement, Role, SharedString, Stateful, Styled, Window,
    div, prelude::*,
};

use crate::{Measure, Tokens};

/// shadcn's Breadcrumb. Every item but the last is a link that reports its
/// index to `on_select`.
pub fn breadcrumb(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = impl Into<SharedString>>,
    tokens: &Tokens,
    on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let items: Vec<SharedString> = items.into_iter().map(Into::into).collect();
    let last = items.len().saturating_sub(1);
    let on_select = Rc::new(on_select);
    let t = *tokens;
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(Measure::space(8.0))
        .text_size(Measure::text(14.0))
        .children(items.into_iter().enumerate().map(move |(index, item)| {
            if index == last {
                return div()
                    .text_color(t.foreground)
                    .child(item)
                    .into_any_element();
            }
            let on_select = on_select.clone();
            let color = t.foreground;
            div()
                .flex()
                .gap(Measure::space(8.0))
                .child(
                    div()
                        .id(index)
                        .role(Role::Link)
                        .aria_label(item.clone())
                        .cursor_pointer()
                        .text_color(t.muted_foreground)
                        .hover(move |style| style.text_color(color))
                        .child(item)
                        .on_click(move |_, window, cx| on_select(&index, window, cx)),
                )
                .child(div().text_color(t.muted_foreground).child("›"))
                .into_any_element()
        }))
}
