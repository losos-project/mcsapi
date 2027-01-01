//! shadcn's Tabs.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{Handler, Measure, Tokens, actions::pressable};

/// shadcn's Tabs: the tab list; draw the selected panel under it yourself.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Tabs {
    id: ElementId,
    titles: Vec<SharedString>,
    selected: usize,
    on_change: Option<Handler<usize>>,
}

impl Tabs {
    /// Tabs titled `tabs` with `selected` active. `id` must be unique among its siblings.
    pub fn new(
        id: impl Into<ElementId>,
        tabs: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            titles: tabs.into_iter().map(Into::into).collect(),
            selected,
            on_change: None,
        }
    }

    /// Calls `handler` with the clicked tab's index.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        div()
            .id(self.id)
            .role(Role::TabList)
            .flex()
            .flex_none()
            // A sunken, bordered track with the active tab raised out of it,
            // as the web interface draws its segmented switchers.
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(t.radius)
            .bg(t.field)
            .border_1()
            .border_color(t.border)
            .children(self.titles.into_iter().enumerate().map(|(index, tab)| {
                let active = index == self.selected;
                let on_click = self.on_change.clone().map(|handler| {
                    Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        handler(&index, window, cx);
                    }) as Handler<ClickEvent>
                });
                pressable(index.into(), false, on_click, &t)
                    .role(Role::Tab)
                    .aria_label(tab.clone())
                    .aria_selected(active)
                    .h(Measure::control(30.0))
                    .px(Measure::space(12.0))
                    .rounded(t.radius)
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .text_size(Measure::text(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active {
                        t.foreground
                    } else {
                        t.muted_foreground
                    })
                    .when(active, |tab| tab.bg(t.muted))
                    .child(tab)
            }))
    }
}
