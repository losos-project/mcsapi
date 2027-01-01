//! A switch between on and off, the one control for a yes-or-no choice.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Toggled, Window, div, prelude::*, px,
};
use ui::EntryMark;

use crate::{Handler, Measure, Tokens, actions::pressable};

/// shadcn's Switch. There is no tick box: whatever is on or off is one of
/// these, and a row that can be picked draws [`Switch::track`].
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Switch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    detail: Option<SharedString>,
    name: Option<SharedString>,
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
            detail: None,
            name: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Sets the text of the switch, which then takes the whole row: the text
    /// at its start, the switch at its end. Clicking either toggles.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes a few words between the label and the switch.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Names a switch without a label for screen readers.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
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

    /// The switch's picture alone, for a row that is the control itself. The
    /// row reports the clicks, `Role::Switch` and the state.
    #[must_use]
    pub fn track(on: bool, tokens: &Tokens) -> Div {
        EntryMark::Switch(on).draw(&tokens.marks())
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
        let name = self.name.or_else(|| self.label.clone());
        let ring = t.ring;
        pressable(self.id, self.disabled, on_click, &t)
            .role(Role::Switch)
            .aria_label(name.unwrap_or_default())
            .aria_toggled(Toggled::from(on))
            // Tab reaches it; only the keys show the ring, not a click.
            .when(!self.disabled, |row| {
                row.tab_index(0)
                    .focus(|style| style)
                    .focus_visible(move |style| style.border_color(ring))
            })
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(px(4.0))
            .justify_start()
            .gap(Measure::space(8.0))
            // A long label wraps where there is no room for it.
            .flex_initial()
            .min_w_0()
            .max_w_full()
            .when_some(self.label, |row, label| {
                let label = div().flex_1().min_w_0().child(label);
                row.w_full().child(label.text_size(Measure::text(14.0)))
            })
            .children(self.detail.map(|detail| {
                let detail = div().min_w_0().child(detail);
                detail.text_size(Measure::text(13.0))
            }))
            .child(Self::track(on, &t).flex_none())
    }
}
