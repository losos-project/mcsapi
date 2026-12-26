//! A switch between on and off.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Toggled, Window, div, prelude::*, px,
};

use crate::{Handler, Tokens, actions::pressable};

/// shadcn's Switch.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Switch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<Handler<bool>>,
}

impl Switch {
    /// A switch, currently `on`. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            label: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Sets the text beside the switch; clicking it toggles too.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Dims the switch and ignores clicks when `false`.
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

impl RenderOnce for Switch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let on = self.on;
        let on_click = self.on_change.map(|handler| {
            Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                handler(&!on, window, cx);
            }) as Handler<ClickEvent>
        });
        // Off is a dark, bordered pill with a dim knob, like the web
        // interface's; on fills with the accent.
        let track = div()
            .flex_none()
            .w(px(32.0))
            .h(px(18.0))
            .p(px(2.0))
            .flex()
            .items_center()
            .rounded_full()
            .border_1()
            .when(on, |track| {
                track.justify_end().bg(t.primary).border_color(t.primary)
            })
            .when(!on, |track| track.bg(t.field).border_color(t.border))
            .child(div().size(px(12.0)).rounded_full().bg(if on {
                t.primary_foreground
            } else {
                t.muted_foreground
            }));
        pressable(self.id, self.disabled, on_click, &t)
            .role(Role::Switch)
            .aria_label(self.label.clone().unwrap_or_default())
            .aria_toggled(Toggled::from(on))
            .gap(px(8.0))
            .rounded_full()
            .child(track)
            .children(self.label)
    }
}
