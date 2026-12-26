//! What is inside a [`ListItem`]: the arrow, the content and the end slot.

use gpui::AnyElement;

use super::{EndSlotVisibility, ListItem};
use crate::{Disclosure, prelude::*};

impl ListItem {
    /// The arrow in front of an item that opens and closes.
    pub(super) fn render_disclosure(&mut self) -> Option<Div> {
        let is_open = self.toggle?;
        let disclosure =
            Disclosure::new("toggle", is_open).on_toggle_expanded(self.on_toggle.take());

        Some(
            div()
                .flex()
                .absolute()
                .left(rems(-1.))
                .when(is_open && !self.always_show_disclosure_icon, |this| {
                    this.visible_on_hover("")
                })
                .child(disclosure),
        )
    }

    pub(super) fn render_content(&mut self, cx: &App) -> Div {
        h_flex()
            .flex_grow_1()
            .flex_shrink_0()
            .flex_basis(relative(0.25))
            .gap(DynamicSpacing::Base06.rems(cx))
            .when(!self.overflow_x, gpui::Styled::overflow_hidden)
            .children(self.start_slot.take())
            .children(std::mem::take(&mut self.children))
    }

    pub(super) fn render_end_slot(&mut self) -> Option<Div> {
        let end_slot = self.end_slot.take();
        match std::mem::take(&mut self.end_slot_visibility) {
            EndSlotVisibility::Always => {
                Some(h_flex().flex_shrink_1().overflow_hidden().child(end_slot?))
            }
            EndSlotVisibility::OnHover => Some(
                h_flex()
                    .flex_shrink_1()
                    .overflow_hidden()
                    .visible_on_hover("list_item")
                    .child(end_slot?),
            ),
            EndSlotVisibility::SwapOnHover(hover_slot) => {
                Some(Self::render_swapped_slots(end_slot, hover_slot))
            }
        }
    }

    /// Shows `end_slot`, and `hover_slot` in its place while the pointer is over the item.
    fn render_swapped_slots(end_slot: Option<AnyElement>, hover_slot: AnyElement) -> Div {
        h_flex()
            .relative()
            .flex_shrink_1()
            .child(h_flex().visible_on_hover("list_item").child(hover_slot))
            .when_some(end_slot, |this, end_slot| {
                this.child(
                    h_flex()
                        .absolute()
                        .inset_0()
                        .justify_end()
                        .overflow_hidden()
                        .group_hover("list_item", gpui::Styled::invisible)
                        .child(end_slot),
                )
            })
    }
}
