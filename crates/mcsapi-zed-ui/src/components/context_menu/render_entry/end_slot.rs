//! The button at the end of an entry.

use super::{ContextMenu, ContextMenuEntry};
use crate::{ButtonCommon, ButtonStyle, IconButtonShape, ListItem, Tooltip, prelude::*};
use gpui::prelude::*;

impl ContextMenu {
    pub(super) fn with_end_slot(
        &self,
        item: ListItem,
        entry: &ContextMenuEntry,
        cx: &Context<Self>,
    ) -> ListItem {
        let ContextMenuEntry {
            end_slot_icon,
            end_slot_title,
            end_slot_handler,
            show_end_slot_on_hover,
            ..
        } = entry;
        let this = cx.weak_entity();

        item.when_some(
            end_slot_icon
                .as_ref()
                .zip(self.end_slot_action.as_ref())
                .zip(end_slot_title.as_ref())
                .zip(end_slot_handler.as_ref()),
            |el, (((icon, action), title), handler)| {
                el.end_slot({
                    let icon_button = IconButton::new("end-slot-icon", *icon)
                        .shape(IconButtonShape::Square)
                        .style(ButtonStyle::Subtle)
                        .tooltip({
                            let action_context = self.action_context.clone();
                            let title = title.clone();
                            let action = action.boxed_clone();
                            move |_window, cx| {
                                action_context
                                    .as_ref()
                                    .map(|focus| {
                                        Tooltip::for_action_in(title.clone(), &*action, focus, cx)
                                    })
                                    .unwrap_or_else(|| {
                                        Tooltip::for_action(title.clone(), &*action, cx)
                                    })
                            }
                        })
                        .on_click({
                            let handler = handler.clone();
                            move |_, window, cx| {
                                handler(None, window, cx);
                                this.update(cx, |this, cx| {
                                    this.rebuild(window, cx);
                                    cx.notify();
                                })
                                .ok();
                            }
                        });

                    if *show_end_slot_on_hover {
                        div()
                            .visible_on_hover("label_container")
                            .child(icon_button)
                            .into_any_element()
                    } else {
                        icon_button.into_any_element()
                    }
                })
            },
        )
    }
}
