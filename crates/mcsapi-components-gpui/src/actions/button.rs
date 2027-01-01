//! shadcn's Button.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*,
};

use super::{ButtonSize, ButtonVariant, pressable};
use crate::{Handler, Measure, Tokens};

/// shadcn's Button, 36 px high with 16 px of padding at the default size,
/// whatever the variant, and smaller without a touchscreen. A label wider
/// than its place ends in "…".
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
            .h(Measure::control(height))
            .px(Measure::space(padding))
            .rounded(t.radius)
            .border_1()
            .border_color(if self.variant == ButtonVariant::Outline {
                t.border
            } else {
                gpui::transparent_black()
            })
            .bg(fill)
            .text_color(text)
            .text_size(Measure::text(14.0))
            .font_weight(FontWeight::MEDIUM)
            .child(div().min_w_0().truncate().child(self.label));
        if self.size == ButtonSize::Icon {
            element = element.w(Measure::control(height));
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
