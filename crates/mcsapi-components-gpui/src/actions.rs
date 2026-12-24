//! Buttons and toggles.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Stateful, StatefulInteractiveElement, Styled, Toggled, Window, div,
    prelude::*, px,
};

use crate::{Handler, Tokens};

pub use mcsapi_ui::controls::{ButtonSize, ButtonVariant};

/// A focusable, clickable box that shows the focus ring and reports clicks,
/// or a dimmed inert box when `disabled`.
pub(crate) fn pressable(
    id: ElementId,
    disabled: bool,
    on_click: Option<Handler<ClickEvent>>,
    tokens: &Tokens,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center();
    if disabled {
        return base.opacity(0.5);
    }
    let ring = tokens.ring;
    let base = base
        .focusable()
        .cursor_pointer()
        .focus(move |style| style.border_color(ring));
    match on_click {
        Some(handler) => base.on_click(move |event, window, cx| handler(event, window, cx)),
        None => base,
    }
}

/// shadcn's Button, 36 px high with 16 px of padding at the default size,
/// whatever the variant. A label wider than its place ends in "…".
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<Handler<ClickEvent>>,
}

impl Button {
    /// A default-variant button labelled `label`, which is also its element ID.
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            id: ElementId::Name(label.clone()),
            label,
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            disabled: false,
            on_click: None,
        }
    }

    /// Sets the element ID, for buttons that share a label.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the look.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Dims the button and ignores clicks when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` when the button is clicked or activated from the keyboard.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// The fill, the text color and the fill under the pointer of a variant:
/// solid for the primary and destructive ones, which Zed's buttons only
/// tint (the web interface's are solid accent with dark text, so mcsapi's
/// are too), muted for the secondary one and clear for the rest.
fn palette(variant: ButtonVariant, t: &Tokens) -> (Hsla, Hsla, Hsla) {
    let clear = gpui::transparent_black();
    match variant {
        ButtonVariant::Destructive => (
            t.destructive,
            t.destructive_foreground,
            t.destructive.opacity(0.9),
        ),
        ButtonVariant::Secondary => (t.secondary, t.foreground, t.hover),
        ButtonVariant::Outline | ButtonVariant::Ghost => (clear, t.foreground, t.hover),
        ButtonVariant::Link => (clear, t.primary, clear),
        ButtonVariant::Default => (t.primary, t.primary_foreground, t.primary.opacity(0.9)),
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::tokens::ensure_installed(cx);
        let t = Tokens::get(cx);
        let (fill, text, hover) = palette(self.variant, &t);
        let (height, padding) = (self.size.height(), self.size.padding_x());
        let link = self.variant == ButtonVariant::Link;
        let mut element = pressable(self.id, self.disabled, self.on_click, &t)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .max_w_full()
            .h(px(height))
            .px(px(padding))
            .rounded(t.radius)
            .border_1()
            .border_color(if self.variant == ButtonVariant::Outline {
                t.border
            } else {
                gpui::transparent_black()
            })
            .bg(fill)
            .text_color(text)
            .text_size(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .child(div().min_w_0().truncate().child(self.label));
        if self.size == ButtonSize::Icon {
            element = element.w(px(height));
        }
        if !self.disabled {
            element = element.hover(move |style| {
                let style = style.bg(hover);
                if link { style.underline() } else { style }
            });
        }
        element
    }
}

/// shadcn's Toggle: a button that stays pressed, raised onto the muted fill.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Toggle {
    id: ElementId,
    label: SharedString,
    pressed: bool,
    disabled: bool,
    height: f32,
    on_toggle: Option<Handler<bool>>,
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
            on_toggle: None,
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
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let pressed = self.pressed;
        let on_click = self.on_toggle.map(|handler| {
            Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                handler(&!pressed, window, cx)
            }) as Handler<ClickEvent>
        });
        let (muted, foreground) = (t.muted, t.foreground);
        let mut toggle = pressable(self.id, self.disabled, on_click, &t)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_toggled(Toggled::from(pressed))
            .h(px(self.height))
            .min_w(px(self.height))
            .px(px(10.0))
            .rounded(t.radius)
            .border_1()
            .border_color(gpui::transparent_black())
            .text_size(px(14.0))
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

/// shadcn's ToggleGroup with single selection.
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
                        handler(&pressed.then_some(index), window, cx)
                    });
                }
                toggle
            }))
    }
}
