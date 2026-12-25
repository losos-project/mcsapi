//! The menu itself: its frame, its keys and pointer handling, and its rows.

use super::render::MenuStyle;
use super::{ContextMenu, ContextMenuEntry, ContextMenuItem, HoverTarget, submenu::SubmenuState};
use crate::{List, prelude::*, utils::WithRemSize};
use gpui::{Focusable, MouseDownEvent, Role, canvas, prelude::*, px};

impl ContextMenu {
    pub(super) fn render_panel(
        &self,
        style: &MenuStyle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> WithRemSize {
        let bounds_cell = self.main_menu_observed_bounds.clone();
        let menu_bounds_measure = canvas(
            {
                move |bounds, _window, _cx| {
                    bounds_cell.set(Some(bounds));
                }
            },
            |_bounds, _state, _window, _cx| {},
        )
        .size_full()
        .absolute()
        .top_0()
        .left_0();

        WithRemSize::new(style.font_size)
            .occlude()
            .font_family(style.font_family.clone())
            .line_height(style.line_height)
            .elevation_2(cx)
            .flex()
            .flex_row()
            .flex_shrink_0()
            .child(
                v_flex()
                    .id("context-menu")
                    .role(Role::Menu)
                    .max_h(vh(0.75, window))
                    .flex_shrink_0()
                    .child(menu_bounds_measure)
                    .when_some(self.fixed_width, |this, width| {
                        this.w(width).overflow_x_hidden()
                    })
                    .when(self.fixed_width.is_none(), |this| {
                        this.min_w(px(200.)).flex_1()
                    })
                    .overflow_y_scroll()
                    .track_focus(&self.focus_handle(cx))
                    .key_context(self.key_context.as_ref())
                    .on_action(cx.listener(ContextMenu::select_first))
                    .on_action(cx.listener(ContextMenu::handle_select_last))
                    .on_action(cx.listener(ContextMenu::select_next))
                    .on_action(cx.listener(ContextMenu::select_previous))
                    .on_action(cx.listener(ContextMenu::select_submenu_child))
                    .on_action(cx.listener(ContextMenu::select_submenu_parent))
                    .on_action(cx.listener(ContextMenu::confirm))
                    .on_action(cx.listener(ContextMenu::secondary_confirm))
                    .on_action(cx.listener(ContextMenu::cancel))
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.hover_target = HoverTarget::MainMenu;
                            if let Some(parent) = &this.main_menu {
                                parent.update(cx, |parent, _| {
                                    parent.hover_target = HoverTarget::Submenu;
                                });
                            }
                        }
                    }))
                    .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        if matches!(&this.submenu_state, SubmenuState::Open(_)) {
                            if let Some(padded_bounds) = this.padded_submenu_bounds() {
                                if padded_bounds.contains(&event.position) {
                                    return;
                                }
                            }
                        }

                        if let Some(parent) = &this.main_menu {
                            let overridden_by_parent_trigger = parent
                                .read(cx)
                                .submenu_trigger_bounds
                                .get()
                                .is_some_and(|bounds| bounds.contains(&event.position));
                            if overridden_by_parent_trigger {
                                return;
                            }
                        }

                        this.cancel(&menu::Cancel, window, cx)
                    }))
                    .when_some(self.end_slot_action.as_ref(), |el, action| {
                        el.on_boxed_action(&**action, cx.listener(ContextMenu::end_slot))
                    })
                    .when(!self.delayed, |mut el| {
                        for item in self.items.iter() {
                            if let ContextMenuItem::Entry(ContextMenuEntry {
                                action: Some(action),
                                disabled: false,
                                ..
                            }) = item
                            {
                                el = el.on_boxed_action(
                                    &**action,
                                    cx.listener(ContextMenu::on_action_dispatch),
                                );
                            }
                        }
                        el
                    })
                    .child(
                        List::new().children(
                            self.items
                                .iter()
                                .enumerate()
                                .map(|(ix, item)| self.render_menu_item(ix, item, window, cx)),
                        ),
                    ),
            )
    }
}
