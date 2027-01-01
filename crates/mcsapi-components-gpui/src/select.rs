//! shadcn's Select.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, Entity, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Stateful, Styled, Window, deferred, div, prelude::*, px,
};

use crate::{Handler, Measure, Tokens, actions::pressable, overlays::backdrop, words::t};

mod list;

/// shadcn's Select: a button that opens a list of options.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Select {
    id: ElementId,
    options: Vec<SharedString>,
    selected: Option<usize>,
    placeholder: SharedString,
    label: Option<SharedString>,
    width: f32,
    disabled: bool,
    on_change: Option<Handler<Option<usize>>>,
}

impl Select {
    /// A select over `options` with `selected` chosen. `id` must be unique
    /// among its siblings; it also keys whether the list is open.
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: Option<usize>,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected,
            placeholder: t!("Select…").into(),
            label: None,
            width: 180.0,
            disabled: false,
            on_change: None,
        }
    }

    /// Sets the text shown while nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets what is chosen here, which only a screen reader says.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the width of the trigger and the list (default 180).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Dims the select and ignores clicks when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` with the chosen index.
    pub fn on_change(
        mut self,
        handler: impl Fn(&Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let open = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let is_open = *open.read(cx) && !self.disabled;
        let trigger = self.trigger(&open, is_open, &t);
        let list = is_open.then(|| {
            // The backdrop takes the clicks beside the list, which closes it.
            let close = open.clone();
            let backdrop = backdrop(window, None, move |_, cx| set_open(&close, false, cx));
            [
                deferred(backdrop).with_priority(1),
                deferred(self.list(&open, window, &t)).with_priority(2),
            ]
        });

        div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_none()
            .max_w_full()
            .child(trigger)
            .children(list.into_iter().flatten())
    }
}

impl Select {
    /// The button, which shows what is selected.
    fn trigger(&self, open: &Entity<bool>, is_open: bool, t: &Tokens) -> Stateful<Div> {
        let (text, color) = match self.selected.and_then(|i| self.options.get(i)) {
            Some(option) => (option.clone(), t.foreground),
            None => (self.placeholder.clone(), t.muted_foreground),
        };
        let toggle = open.clone();
        let on_click = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let is_open = *toggle.read(cx);
            set_open(&toggle, !is_open, cx);
        };

        pressable("trigger".into(), self.disabled, Some(Rc::new(on_click)), t)
            .role(Role::ComboBox)
            .aria_value(text.clone())
            .aria_expanded(is_open)
            .when_some(
                self.label.clone(),
                gpui::StatefulInteractiveElement::aria_label,
            )
            .w(px(self.width))
            .max_w_full()
            .h(Measure::control(36.0))
            .px(Measure::space(12.0))
            .justify_between()
            .border_1()
            .border_color(if is_open { t.ring } else { t.border })
            .rounded(t.radius)
            .text_size(Measure::text(14.0))
            .text_color(color)
            .child(div().min_w_0().truncate().child(text))
            .child(div().text_color(t.muted_foreground).child("⌄"))
    }
}

/// Opens or closes the list whose state `open` holds.
fn set_open(open: &Entity<bool>, is_open: bool, cx: &mut App) {
    open.update(cx, |open, cx| {
        *open = is_open;
        cx.notify();
    });
}
