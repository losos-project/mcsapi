//! shadcn's Checkbox, in the geometry of the egui one.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::{Handler, Tokens, actions::pressable};

/// shadcn's Checkbox.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<Handler<bool>>,
}

impl Checkbox {
    /// A checkbox, currently `checked`. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            label: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Sets the text beside the box; clicking it toggles too.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Dims the checkbox and ignores clicks when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` with the new state when toggled.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let checked = self.checked;
        let on_change = self.on_change;
        let click: Option<Handler<ClickEvent>> = on_change.map(|handler| {
            Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                handler(&!checked, window, cx);
            }) as Handler<ClickEvent>
        });
        // The box is 16 px, as egui draws it, and the row 17 px high.
        let control = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(16.0))
            .rounded(px(4.0))
            .text_size(px(12.0))
            .when(checked, |c| {
                c.bg(t.primary).text_color(t.primary_foreground).child("✓")
            })
            .when(!checked, |c| c.border_1().border_color(t.muted_foreground));
        let mut row = pressable(self.id, self.disabled, click, &t)
            .justify_start()
            .gap(px(8.0))
            .min_h(px(17.0))
            .child(control);
        if let Some(label) = self.label {
            row = row.child(div().text_size(px(14.0)).child(label));
        }
        row
    }
}
