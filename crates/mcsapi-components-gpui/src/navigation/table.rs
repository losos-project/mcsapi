//! shadcn's Table.

use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*,
};

use crate::{Measure, Tokens};

/// shadcn's Table: a header row over rows highlighted on hover.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Table {
    header: Vec<SharedString>,
    rows: Vec<Vec<SharedString>>,
    caption: Option<SharedString>,
}

impl Table {
    /// A table with column titles `header` and text cells `rows`.
    pub fn new(
        header: impl IntoIterator<Item = impl Into<SharedString>>,
        rows: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<SharedString>>>,
    ) -> Self {
        Self {
            header: header.into_iter().map(Into::into).collect(),
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
            caption: None,
        }
    }

    /// Sets a muted caption under the table.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

impl RenderOnce for Table {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let row = |cells: Vec<SharedString>, color| {
            div()
                .flex()
                .h(Measure::control(40.0))
                .items_center()
                .border_b_1()
                .border_color(t.border)
                .text_color(color)
                .children(cells.into_iter().map(|cell| {
                    div()
                        .flex_1()
                        .px(Measure::space(8.0))
                        .truncate()
                        .child(cell)
                }))
        };
        let hover = t.muted.opacity(0.5);
        div()
            .flex()
            .flex_col()
            .w_full()
            .text_size(Measure::text(14.0))
            .child(row(self.header, t.muted_foreground).font_weight(FontWeight::MEDIUM))
            .children(self.rows.into_iter().enumerate().map(|(index, cells)| {
                row(cells, t.foreground)
                    .id(index)
                    .hover(move |style| style.bg(hover))
            }))
            .children(self.caption.map(|caption| {
                div()
                    .pt(Measure::space(12.0))
                    .flex()
                    .justify_center()
                    .text_color(t.muted_foreground)
                    .child(caption)
            }))
    }
}
