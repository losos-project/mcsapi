//! shadcn's Toggle and `ToggleGroup`.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Toggled, Window, div, prelude::*, px,
};

use super::pressable;
use crate::{Handler, Measure, Tokens};

/// shadcn's Toggle: a button that stays pressed, raised onto the muted fill.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Toggle {
    id: ElementId,
    label: SharedString,
    pressed: bool,
    disabled: bool,
    height: f32,
    handler: Option<Handler<bool>>,
}

impl Toggle {
    /// A toggle labelled `label` (also its element ID), currently `pressed`.
    pub fn new(label: impl Into<SharedString>, pressed: bool) -> Self {
        let label = label.into();
        Self {
            id: ElementId::Name(label.clone()),
            label,
            pressed,
            disabled: false,
            height: 36.0,
            handler: None,
        }
    }

    /// Sets the element ID, for toggles that share a label.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Dims the toggle and ignores clicks when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` with the new pressed state when clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.handler = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let pressed = self.pressed;
        let on_click = self.handler.map(|handler| {
            Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                handler(&!pressed, window, cx);
            }) as Handler<ClickEvent>
        });
        let (muted, foreground) = (t.muted, t.foreground);
        let mut toggle = pressable(self.id, self.disabled, on_click, &t)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_toggled(Toggled::from(pressed))
            .h(Measure::control(self.height))
            .min_w(Measure::control(self.height))
            .px(Measure::space(10.0))
            .rounded(t.radius)
            .border_1()
            .border_color(gpui::transparent_black())
            .text_size(Measure::text(14.0))
            .text_color(if pressed {
                t.foreground
            } else {
                t.muted_foreground
            })
            .when(pressed, |toggle| toggle.bg(t.muted))
            .child(self.label);
        if !self.disabled {
            toggle = toggle.hover(move |style| style.bg(muted).text_color(foreground));
        }
        toggle
    }
}

/// shadcn's `ToggleGroup` with single selection.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct ToggleGroup {
    id: ElementId,
    items: Vec<SharedString>,
    selected: Option<usize>,
    disabled: bool,
    on_select: Option<Handler<Option<usize>>>,
}

impl ToggleGroup {
    /// A group over `items` with `selected` pressed. `id` must be unique among
    /// its siblings.
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: Option<usize>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected,
            disabled: false,
            on_select: None,
        }
    }

    /// Dims the group and ignores clicks when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` with the new selection; clicking the pressed item clears it.
    pub fn on_select(
        mut self,
        handler: impl Fn(&Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let selected = self.selected;
        // One sunken, bordered segment holding the items, like the web
        // interface's system/light/dark switcher.
        div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .flex_none()
            .p(px(2.0))
            .gap(px(2.0))
            .bg(t.field)
            .border_1()
            .border_color(t.border)
            .rounded(t.radius)
            .children(self.items.into_iter().enumerate().map(|(index, item)| {
                let mut toggle = Toggle::new(item, selected == Some(index))
                    .id(index)
                    .enabled(!self.disabled);
                toggle.height = 30.0;
                if let Some(handler) = self.on_select.clone() {
                    toggle = toggle.on_toggle(move |pressed, window, cx| {
                        handler(&pressed.then_some(index), window, cx);
                    });
                }
                toggle
            }))
    }
}
