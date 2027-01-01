//! The options of a [`Select`], which show over the content below it.

use gpui::{
    Anchored, App, ElementId, Entity, ParentElement, Role, SharedString, Stateful, Styled, Window,
    anchored, div, point, prelude::*, px,
};
use ui::EntryMark;

use super::{Select, set_open};
use crate::{Measure, ScrollArea, Tokens};

impl Select {
    /// The list scrolls from this height, in pixels.
    const TALLEST: f32 = 360.0;

    pub(super) fn list(&self, open: &Entity<bool>, window: &Window, t: &Tokens) -> Anchored {
        let room = f32::from(window.viewport_size().height);
        let options = self
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| self.option(index, option, open, t));

        anchored()
            .position_mode(gpui::AnchoredPositionMode::Local)
            .position(point(px(0.0), Measure::control(36.0) + px(4.0)))
            .snap_to_window()
            .child(
                ScrollArea::down(ElementId::from((self.id.clone(), "list")))
                    .up_to(Self::TALLEST.min(room))
                    .role(Role::ListBox)
                    .occlude()
                    .w(px(self.width))
                    .p(Measure::space(4.0))
                    .bg(t.background)
                    .border_1()
                    .border_color(t.border)
                    .rounded(t.radius)
                    .shadow_md()
                    .text_size(Measure::text(14.0))
                    .text_color(t.foreground)
                    .children(options),
            )
    }

    /// One option. A click chooses it and closes the list.
    fn option(
        &self,
        index: usize,
        option: &SharedString,
        open: &Entity<bool>,
        t: &Tokens,
    ) -> Stateful<gpui::Div> {
        let chosen = self.selected == Some(index);
        let (open, handler) = (open.clone(), self.on_change.clone());
        let hover = t.hover;

        div()
            .id(index)
            .role(Role::ListBoxOption)
            .aria_label(option.clone())
            .aria_selected(chosen)
            .flex()
            .items_center()
            .justify_between()
            .px(Measure::space(8.0))
            .py(Measure::space(6.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(div().min_w_0().child(option.clone()))
            .child(EntryMark::Choice(chosen).draw(&t.marks()))
            .on_click(move |_, window, cx: &mut App| {
                set_open(&open, false, cx);
                if let Some(handler) = &handler {
                    handler(&Some(index), window, cx);
                }
            })
    }
}
