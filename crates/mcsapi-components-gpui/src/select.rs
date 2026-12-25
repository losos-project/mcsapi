//! shadcn's Select.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Window, anchored, deferred, div, point, prelude::*, px,
};

use crate::{Handler, ScrollArea, Tokens, actions::pressable};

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
    /// The list scrolls from this height, in pixels.
    const TALLEST: f32 = 360.0;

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
            placeholder: "Select…".into(),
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
        let (text, color) = match self.selected.and_then(|i| self.options.get(i)) {
            Some(option) => (option.clone(), t.foreground),
            None => (self.placeholder.clone(), t.muted_foreground),
        };
        let toggle = open.clone();
        let trigger = pressable(
            "trigger".into(),
            self.disabled,
            Some(Rc::new(
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    toggle.update(cx, |open, cx| {
                        *open = !*open;
                        cx.notify();
                    });
                },
            )),
            &t,
        )
        .role(Role::ComboBox)
        .aria_value(text.clone())
        .aria_expanded(is_open)
        .when_some(self.label, gpui::StatefulInteractiveElement::aria_label)
        .w(px(self.width))
        .max_w_full()
        .h(px(36.0))
        .px(px(12.0))
        .justify_between()
        .border_1()
        .border_color(if is_open { t.ring } else { t.border })
        .rounded(t.radius)
        .text_size(px(14.0))
        .text_color(color)
        .child(div().min_w_0().truncate().child(text))
        .child(div().text_color(t.muted_foreground).child("⌄"));

        let room = f32::from(window.viewport_size().height);
        let list = is_open.then(|| {
            let close = open.clone();
            let options = self.options.iter().enumerate().map(|(index, option)| {
                let chosen = self.selected == Some(index);
                let (open, handler) = (open.clone(), self.on_change.clone());
                let hover = t.hover;
                div()
                    .id(index)
                    .role(Role::ListBoxOption)
                    .aria_label(option.clone())
                    .aria_selected(chosen)
                    .flex()
                    .justify_between()
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .child(div().min_w_0().child(option.clone()))
                    .children(chosen.then_some("✓"))
                    .on_click(move |_, window, cx| {
                        open.update(cx, |open, cx| {
                            *open = false;
                            cx.notify();
                        });
                        if let Some(handler) = &handler {
                            handler(&Some(index), window, cx);
                        }
                    })
            });
            let backdrop = crate::overlays::backdrop(window, None, move |_, cx| {
                close.update(cx, |open, cx| {
                    *open = false;
                    cx.notify();
                });
            });
            [
                deferred(backdrop).with_priority(1).into_any_element(),
                deferred(
                    anchored()
                        .position_mode(gpui::AnchoredPositionMode::Local)
                        .position(point(px(0.0), px(40.0)))
                        .snap_to_window()
                        .child(
                            ScrollArea::down(ElementId::from((self.id.clone(), "list")))
                                .up_to(Self::TALLEST.min(room))
                                .role(Role::ListBox)
                                .occlude()
                                .w(px(self.width))
                                .p(px(4.0))
                                .bg(t.background)
                                .border_1()
                                .border_color(t.border)
                                .rounded(t.radius)
                                .shadow_md()
                                .text_size(px(14.0))
                                .text_color(t.foreground)
                                .children(options),
                        ),
                )
                .with_priority(2)
                .into_any_element(),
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
