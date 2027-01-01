//! shadcn's Collapsible and the items of its Accordion.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{Measure, Tokens, actions::pressable};

/// shadcn's Collapsible: a header that shows or hides its children. It
/// remembers whether it is open under its ID.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Collapsible {
    id: ElementId,
    title: SharedString,
    default_open: bool,
    divider: bool,
    children: Vec<AnyElement>,
}

impl Collapsible {
    /// A closed collapsible titled `title`. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            default_open: false,
            divider: false,
            children: Vec::new(),
        }
    }

    /// Starts open the first time it is shown.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let default_open = self.default_open;
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, _| default_open);
        let open = *state.read(cx);
        let header = pressable(
            "header".into(),
            false,
            Some(Rc::new(
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    state.update(cx, |open, cx| {
                        *open = !*open;
                        cx.notify();
                    });
                },
            )),
            &t,
        )
        .role(Role::Button)
        .aria_label(self.title.clone())
        .aria_expanded(open)
        .w_full()
        .h(Measure::control(44.0))
        .justify_between()
        .border_1()
        .border_color(gpui::transparent_black())
        .rounded(px(4.0))
        .text_size(Measure::text(14.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.foreground)
        .hover(gpui::Styled::underline)
        .child(div().min_w_0().truncate().child(self.title))
        .child(
            div()
                .text_color(t.muted_foreground)
                .child(if open { "⌃" } else { "⌄" }),
        );
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .when(self.divider, |item| {
                item.border_b_1().border_color(t.border)
            })
            .child(header)
            .when(open, |item| {
                item.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(Measure::space(4.0))
                        .pb(Measure::space(12.0))
                        .text_size(Measure::text(14.0))
                        .text_color(t.foreground)
                        .children(self.children),
                )
            })
    }
}

/// shadcn's `AccordionItem`: a [`Collapsible`] with a rule under it. Stack
/// several to build an accordion.
pub fn accordion_item(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Collapsible {
    Collapsible {
        divider: true,
        ..Collapsible::new(id, title)
    }
}
