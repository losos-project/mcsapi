//! The list of specimens to pick from.

use gpui::{App, Context, Div, IntoElement, ParentElement, Styled, Window, div, prelude::*, px};
use mcsapi_components_gpui::{Input, Measure, Tokens};

use super::GalleryView;
use crate::{Category, Specimen, specimens};

impl GalleryView {
    pub(super) fn sidebar(&mut self, t: &Tokens, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let query = self.search.read(cx).text().to_owned();
        let mut sidebar = div()
            .id("sidebar")
            .flex()
            .flex_col()
            .flex_none()
            .overflow_y_scroll()
            .w(px(220.0))
            // A sunken, bordered panel, like the web interface's sidebar.
            .p(Measure::space(8.0))
            .bg(t.field)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .gap(px(2.0))
            .child(Input::new(&self.search))
            .child(div().h(px(8.0)))
            .child(nav_button(
                "All widgets",
                self.selected.is_none(),
                t,
                cx.listener(|this, _, _, cx| {
                    this.selected = None;
                    cx.notify();
                }),
            ));
        for category in Category::ALL {
            let items: Vec<&'static Specimen> = specimens()
                .filter(|s| s.category == category && s.matches(&query))
                .collect();
            if items.is_empty() {
                continue;
            }
            sidebar = sidebar.child(
                div()
                    .flex_none()
                    .pt(Measure::space(12.0))
                    .pb(Measure::space(4.0))
                    .text_size(Measure::text(12.0))
                    .text_color(t.muted_foreground)
                    .child(category.name()),
            );
            for specimen in items {
                let name = specimen.name;
                sidebar = sidebar.child(nav_button(
                    name,
                    self.selected == Some(name),
                    t,
                    cx.listener(move |this, _, _, cx| {
                        this.selected = Some(name);
                        cx.notify();
                    }),
                ));
            }
        }
        sidebar
    }
}

fn nav_button(
    text: &'static str,
    selected: bool,
    tokens: &Tokens,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    // The selected entry is a solid accent pill with a chevron, as in the
    // web interface's navigation tree.
    let hover = tokens.hover;
    div()
        .id(text)
        .flex_none()
        .w_full()
        .h(Measure::control(32.0))
        .px(Measure::space(10.0))
        .flex()
        .items_center()
        .justify_between()
        .rounded(tokens.radius)
        .cursor_pointer()
        .text_color(tokens.foreground)
        .when(selected, |item| {
            item.bg(tokens.primary)
                .text_color(tokens.primary_foreground)
        })
        .when(!selected, |item| item.hover(move |style| style.bg(hover)))
        .child(text)
        .when(selected, |item| item.child("›"))
        .on_click(on_click)
}
