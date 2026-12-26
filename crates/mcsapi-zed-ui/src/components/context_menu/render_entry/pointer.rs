//! What moving the pointer over an entry does to the selection and to open submenus.

use super::super::{
    ContextMenu, ContextMenuItem, HoverTarget,
    submenu::{SubmenuOpenTrigger, SubmenuState},
};
use crate::ListItem;
use gpui::prelude::*;

impl ContextMenu {
    pub(super) fn with_entry_pointer_handlers(
        &self,
        item: ListItem,
        ix: usize,
        disabled: bool,
        cx: &mut Context<Self>,
    ) -> ListItem {
        item.when(self.main_menu.is_none() && !disabled, |item| {
            item.on_hover(cx.listener(move |this, hovered, window, cx| {
                if *hovered {
                    this.clear_selected();
                    this.suppress_focus_selection = true;
                    window.focus(&this.focus_handle.clone(), cx);

                    if let SubmenuState::Open(open_submenu) = &this.submenu_state
                        && open_submenu.item_index != ix
                    {
                        this.close_submenu(false, cx);
                        cx.notify();
                    }
                }
            }))
        })
        .when(self.main_menu.is_some(), |item| {
            item.on_click(cx.listener(move |this, _, window, cx| {
                if matches!(
                    &this.submenu_state,
                    SubmenuState::Open(open_submenu) if open_submenu.item_index == ix
                ) {
                    return;
                }

                if let Some(ContextMenuItem::Submenu { builder, .. }) = this.items.get(ix) {
                    this.open_submenu(
                        ix,
                        &builder.clone(),
                        SubmenuOpenTrigger::Pointer,
                        window,
                        cx,
                    );
                }
            }))
            .on_hover(cx.listener(move |this, hovered, window, cx| {
                if *hovered {
                    this.clear_selected();
                    cx.notify();
                }

                if let Some(parent) = &this.main_menu {
                    let mouse_pos = window.mouse_position();
                    let parent_clone = parent.clone();

                    if *hovered {
                        parent.update(cx, |parent, _| {
                            parent.clear_selected();
                            parent.hover_target = HoverTarget::Submenu;
                        });
                    } else {
                        parent_clone.update(cx, |parent, cx| {
                            if matches!(&parent.submenu_state, SubmenuState::Open(_)) {
                                // Only close if mouse is to the left of the safety threshold
                                // (prevents accidental close when moving diagonally toward submenu)
                                let should_close = parent
                                    .submenu_trigger
                                    .safety_threshold_x
                                    .is_none_or(|threshold_x| mouse_pos.x < threshold_x);

                                if should_close {
                                    parent.close_submenu(true, cx);
                                }
                            }
                        });
                    }
                }
            }))
        })
    }
}
