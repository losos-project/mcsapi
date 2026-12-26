//! The menu itself: its frame, its keys and pointer handling, and its rows.

use super::render::MenuStyle;
use super::{ContextMenu, ContextMenuEntry, ContextMenuItem, HoverTarget, submenu::SubmenuState};
use crate::{List, prelude::*, utils::WithRemSize};
use gpui::{Focusable, MouseDownEvent, Role, prelude::*, px};

impl ContextMenu {
    pub(super) fn render_panel(
        &self,
        style: &MenuStyle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> WithRemSize {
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
                    .child(self.measure_bounds())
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
                            this.take_hover(cx);
                        }
                    }))
                    .on_mouse_down_out(cx.listener(Self::cancel_unless_in_submenu))
                    .when_some(self.end_slot_action.as_ref(), |el, action| {
                        el.on_boxed_action(&**action, cx.listener(ContextMenu::end_slot))
                    })
                    .when(!self.delayed, |mut el| {
                        for item in &self.items {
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

    /// Notes that the pointer is over this menu, and so over the submenu of its main menu.
    fn take_hover(&mut self, cx: &mut Context<Self>) {
        self.hover_target = HoverTarget::MainMenu;
        if let Some(parent) = &self.main_menu {
            parent.update(cx, |parent, _| {
                parent.hover_target = HoverTarget::Submenu;
            });
        }
    }

    /// Closes the menu for a press outside it, unless the press belongs to its submenu or to the
    /// row that opened this menu.
    fn cancel_unless_in_submenu(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let in_submenu = matches!(&self.submenu_state, SubmenuState::Open(_))
            && self
                .padded_submenu_bounds()
                .is_some_and(|bounds| bounds.contains(&event.position));
        if in_submenu {
            return;
        }

        let on_parent_trigger = self.main_menu.as_ref().is_some_and(|parent| {
            let trigger_bounds = parent.read(cx).submenu_trigger.bounds.get();
            trigger_bounds.is_some_and(|bounds| bounds.contains(&event.position))
        });
        if on_parent_trigger {
            return;
        }

        self.cancel(&menu::Cancel, window, cx);
    }
}
