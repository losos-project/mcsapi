//! shadcn's Alert.

use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
};

use crate::{Measure, Tokens};

pub use mcsapi_ui::controls::AlertVariant;

/// shadcn's Alert: a callout with a title and an optional description.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    variant: AlertVariant,
}

impl Alert {
    /// A default-variant alert titled `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: AlertVariant::Default,
        }
    }

    /// Sets the description under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the look.
    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let (title, body) = if self.variant == AlertVariant::Destructive {
            (t.destructive, t.destructive.opacity(0.9))
        } else {
            (t.foreground, t.muted_foreground)
        };
        let mut alert = div()
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .px(Measure::space(16.0))
            .py(Measure::space(12.0))
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .text_size(Measure::text(14.0))
            .child(
                div()
                    .text_color(title)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title),
            );
        if let Some(description) = self.description {
            alert = alert.child(div().text_color(body).child(description));
        }
        alert
    }
}
