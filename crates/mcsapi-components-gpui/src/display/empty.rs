//! What a view shows when it has nothing in it.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};

use crate::{Measure, Tokens};

/// shadcn's Empty: what a view shows when it has nothing in it, with optional
/// actions as children.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Empty {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Empty {
    /// An empty state titled `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            children: Vec::new(),
        }
    }

    /// Sets the line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a glyph shown in a tile above the title.
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl ParentElement for Empty {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Empty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(Measure::space(8.0))
            .p(Measure::space(24.0))
            .border_1()
            .border_dashed()
            .border_color(t.border)
            .rounded(t.card_radius())
            .text_color(t.foreground)
            .children(self.icon.map(|icon| {
                div()
                    .size(px(40.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius)
                    .bg(t.muted)
                    .text_size(Measure::text(20.0))
                    .child(icon)
            }))
            .child(
                div()
                    .text_size(Measure::text(18.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title),
            )
            .children(self.description.map(|description| {
                div()
                    .text_size(Measure::text(14.0))
                    .text_color(t.muted_foreground)
                    .text_center()
                    .child(description)
            }))
            .children((!self.children.is_empty()).then(|| {
                div()
                    .flex()
                    .gap(Measure::space(8.0))
                    .mt(Measure::space(8.0))
                    .children(self.children)
            }))
    }
}
