//! How a [`ContextMenuEntry`] is drawn.

mod end_slot;
mod label;
mod pointer;

use super::{ContextMenu, ContextMenuEntry};
use crate::{KeyBinding, ListItem, prelude::*};
use gpui::{DismissEvent, Role, prelude::*};

impl ContextMenu {
    pub(super) fn render_menu_entry(
        &self,
        ix: usize,
        entry: &ContextMenuEntry,
        is_active_descendant: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let ContextMenuEntry {
            toggle,
            label,
            handler,
            icon,
            icon_size,
            icon_color,
            action,
            disabled,
            documentation_aside,
            ..
        } = entry;
        // Report the item's keyboard shortcut to assistive technology, resolving
        // the action's binding the same way the visible accelerator (rendered
        // below) is.
        let keyboard_shortcut = action.as_ref().and_then(|action| {
            let binding = self
                .action_context
                .as_ref()
                .map(|focus| KeyBinding::for_action_in(&**action, focus, cx))
                .unwrap_or_else(|| KeyBinding::for_action(&**action, cx));
            binding.keyboard_shortcut_text(window, cx)
        });

        let handler = handler.clone();
        let menu = cx.entity().downgrade();

        let icon_color = if *disabled {
            Color::Muted
        } else if toggle.is_some() {
            icon_color.unwrap_or(Color::Accent)
        } else {
            icon_color.unwrap_or(Color::Default)
        };

        let label_color = if *disabled {
            Color::Disabled
        } else {
            Color::Default
        };

        let label_element = entry.render_label(icon_color, label_color);

        let item = ListItem::new(ix)
            .group_name("label_container")
            .inset(true)
            .spacing(self.spacing)
            .disabled(*disabled)
            .aria_role(if toggle.is_some() {
                Role::MenuItemCheckBox
            } else {
                Role::MenuItem
            })
            .when_some(*toggle, |item, (_, checked)| item.aria_checked(checked))
            .when(is_active_descendant, |item| item.aria_active_descendant())
            .aria_label(label.clone())
            .when_some(keyboard_shortcut, |item, keyboard_shortcut| {
                item.aria_keyshortcuts(keyboard_shortcut)
            })
            .toggle_state(Some(ix) == self.selected_index);
        let item = self.with_entry_pointer_handlers(item, ix, *disabled, cx);
        let item = item
            .when_some(*toggle, |list_item, (position, toggled)| {
                let contents = div()
                    .flex_none()
                    .child(
                        Icon::new(icon.unwrap_or(IconName::Check))
                            .color(icon_color)
                            .size(*icon_size),
                    )
                    .when(!toggled, |contents| contents.invisible());

                match position {
                    IconPosition::Start => list_item.start_slot(contents),
                    IconPosition::End => list_item.end_slot(contents),
                }
            })
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .child(label_element)
                    .debug_selector(|| format!("MENU_ITEM-{}", label))
                    .children(action.as_ref().map(|action| {
                        let binding = self
                            .action_context
                            .as_ref()
                            .map(|focus| KeyBinding::for_action_in(&**action, focus, cx))
                            .unwrap_or_else(|| KeyBinding::for_action(&**action, cx));

                        div()
                            .ml_4()
                            .child(binding.disabled(*disabled))
                            .when(*disabled && documentation_aside.is_some(), |parent| {
                                parent.invisible()
                            })
                    }))
                    .when(*disabled && documentation_aside.is_some(), |parent| {
                        parent.child(
                            Icon::new(IconName::Info)
                                .size(IconSize::XSmall)
                                .color(Color::Muted),
                        )
                    }),
            );
        let item = self.with_end_slot(item, entry, cx).on_click({
            let context = self.action_context.clone();
            let keep_open_on_confirm = self.keep_open_on_confirm;
            move |_, window, cx| {
                handler(context.as_ref(), window, cx);
                menu.update(cx, |menu, cx| {
                    menu.clicked = true;
                    if keep_open_on_confirm {
                        menu.rebuild(window, cx);
                    } else {
                        cx.emit(DismissEvent);
                    }
                })
                .ok();
            }
        });

        self.with_documentation_aside(
            div().id(("context-menu-child", ix)),
            ix,
            documentation_aside,
            cx,
        )
        .child(item)
        .into_any_element()
    }
}
