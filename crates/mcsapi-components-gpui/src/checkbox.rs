//! shadcn's Checkbox, in a row as high as a line of text.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Toggled, Window, div, prelude::*, px,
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
        // The box is 16 px and the row 17 px high.
        let control = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .size(px(16.0))
            .rounded(px(4.0))
            .text_size(px(12.0))
            .when(checked, |c| {
                c.bg(t.primary).text_color(t.primary_foreground).child("✓")
            })
            .when(!checked, |c| c.border_1().border_color(t.muted_foreground));
        let mut row = pressable(self.id, self.disabled, click, &t)
            .role(Role::CheckBox)
            .aria_label(self.label.clone().unwrap_or_default())
            .aria_toggled(Toggled::from(checked))
            .justify_start()
            .gap(px(8.0))
            .min_h(px(17.0))
            // A long label wraps where there is no room for it.
            .flex_initial()
            .min_w_0()
            .max_w_full()
            .child(control);
        if let Some(label) = self.label {
            row = row.child(div().min_w_0().text_size(px(14.0)).child(label));
        }
        row
    }
}
