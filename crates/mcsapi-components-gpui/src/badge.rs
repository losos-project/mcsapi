//! Badges and key caps: a word or two in a box.

use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::{Measure, Tokens};

pub use mcsapi_ui::controls::BadgeVariant;

/// shadcn's Badge: a small pill of text.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Badge {
    text: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    /// A default-variant badge.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            variant: BadgeVariant::Default,
        }
    }

    /// Sets the look.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let clear = gpui::transparent_black();
        let (fill, border, text) = match self.variant {
            BadgeVariant::Secondary => (t.secondary, clear, t.muted_foreground),
            BadgeVariant::Destructive => (t.destructive, clear, t.destructive_foreground),
            BadgeVariant::Outline => (clear, t.border, t.foreground),
            BadgeVariant::Default => (t.primary, clear, t.primary_foreground),
        };
        div()
            .flex_none()
            .max_w_full()
            .flex()
            .items_center()
            .px(Measure::space(8.0))
            .py(px(2.0))
            .rounded_full()
            .border_1()
            .border_color(border)
            .bg(fill)
            .text_size(Measure::text(12.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(text)
            .child(div().min_w_0().truncate().child(self.text))
    }
}

/// shadcn's Kbd: a key cap.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Kbd(SharedString);

impl Kbd {
    /// A key cap showing `key`.
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self(key.into())
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        div()
            .flex_none()
            .h(px(20.0))
            .min_w(px(20.0))
            .px(Measure::space(4.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.0))
            .bg(t.muted)
            .text_size(Measure::text(12.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.muted_foreground)
            .child(self.0)
    }
}
