//! A bordered surface with a header.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div,
};

use crate::{Measure, Tokens};

/// shadcn's Card: a bordered surface with an optional header over its children.
#[derive(Default, IntoElement)]
#[must_use = "add it as a child"]
pub struct Card {
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Card {
    /// A card with no header.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the header title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the header description, shown under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let mut card = div()
            .flex()
            .flex_col()
            .gap(Measure::space(6.0))
            .p(Measure::space(24.0))
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .text_color(t.foreground);
        if let Some(title) = self.title {
            card = card.child(
                div()
                    .text_size(Measure::text(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            );
        }
        if let Some(description) = self.description {
            card = card.child(
                div()
                    .text_size(Measure::text(14.0))
                    .text_color(t.muted_foreground)
                    .child(description),
            );
        }
        if !self.children.is_empty() {
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Measure::space(8.0))
                    .mt(Measure::space(12.0))
                    .text_size(Measure::text(14.0))
                    .children(self.children),
            );
        }
        card
    }
}
