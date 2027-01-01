//! One choice from a list.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Toggled, Window, div, prelude::*, px,
};

use crate::{Handler, Measure, Tokens, actions::pressable};

/// A box and a label that toggle together, shared by checkbox and switch.
fn labelled(
    id: ElementId,
    control: impl IntoElement,
    label: Option<SharedString>,
    disabled: bool,
    on_click: Option<Handler<ClickEvent>>,
    tokens: &Tokens,
) -> gpui::Stateful<gpui::Div> {
    pressable(id, disabled, on_click, tokens)
        .gap(Measure::space(8.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(gpui::transparent_black())
        .text_size(Measure::text(14.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tokens.foreground)
        .child(control)
        .children(label)
}

/// shadcn's `RadioGroup`: exactly one choice from a list.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct RadioGroup {
    id: ElementId,
    options: Vec<SharedString>,
    selected: usize,
    disabled: bool,
    on_change: Option<Handler<usize>>,
}

impl RadioGroup {
    /// A group over `options` with `selected` chosen. `id` must be unique among
    /// its siblings.
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected,
            disabled: false,
            on_change: None,
        }
    }

    /// Dims the group and ignores clicks when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` with the newly chosen index.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        div()
            .id(self.id)
            .role(Role::RadioGroup)
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .children(self.options.into_iter().enumerate().map(|(index, option)| {
                let chosen = index == self.selected;
                let dot = div()
                    .flex_none()
                    .size(px(16.0))
                    .rounded_full()
                    .border_1()
                    .border_color(if chosen { t.primary } else { t.border })
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(chosen, |dot| {
                        dot.child(div().size(px(8.0)).rounded_full().bg(t.primary))
                    });
                let on_click = self.on_change.clone().map(|handler| {
                    Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        handler(&index, window, cx);
                    }) as Handler<ClickEvent>
                });
                let name = option.clone();
                labelled(index.into(), dot, Some(option), self.disabled, on_click, &t)
                    .role(Role::RadioButton)
                    .aria_label(name)
                    .aria_toggled(Toggled::from(chosen))
            }))
    }
}
