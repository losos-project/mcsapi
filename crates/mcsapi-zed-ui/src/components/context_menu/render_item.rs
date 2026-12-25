//! How each kind of row is drawn.

use super::{ContextMenu, ContextMenuItem};
use crate::{ButtonCommon, ButtonStyle, ListItem, ListSeparator, ListSubHeader, prelude::*};
use gpui::{DismissEvent, Role, prelude::*};

impl ContextMenu {
    pub(super) fn render_menu_item(
        &self,
        ix: usize,
        item: &ContextMenuItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // The menu keeps real focus on its container, so for assistive
        // technology to track the selected item we report it as the active
        // descendant. GPUI only honors this while the menu actually holds
        // focus, so we mark the selected item unconditionally here.
        let is_active_descendant = |selectable: bool| selectable && Some(ix) == self.selected_index;
        match item {
            ContextMenuItem::Separator => ListSeparator.into_any_element(),
            ContextMenuItem::Header(header) => ListSubHeader::new(header.clone())
                .inset(true)
                .into_any_element(),
            ContextMenuItem::HeaderWithLink(header, label, url) => {
                let url = url.clone();
                let link_id = ElementId::Name(format!("link-{}", url).into());
                ListSubHeader::new(header.clone())
                    .inset(true)
                    .end_slot(
                        Button::new(link_id, label.clone())
                            .color(Color::Muted)
                            .label_size(LabelSize::Small)
                            .size(ButtonSize::None)
                            .style(ButtonStyle::Transparent)
                            .on_click(move |_, _, cx| {
                                let url = url.clone();
                                cx.open_url(&url);
                            })
                            .into_any_element(),
                    )
                    .into_any_element()
            }
            ContextMenuItem::Label(label) => ListItem::new(ix)
                .inset(true)
                .spacing(self.spacing)
                .disabled(true)
                .child(Label::new(label.clone()))
                .into_any_element(),
            ContextMenuItem::Entry(entry) => self
                .render_menu_entry(ix, entry, is_active_descendant(true), window, cx)
                .into_any_element(),
            ContextMenuItem::CustomEntry {
                entry_render,
                handler,
                selectable,
                documentation_aside,
                ..
            } => {
                let handler = handler.clone();
                let menu = cx.entity().downgrade();
                let selectable = *selectable;

                self.with_documentation_aside(
                    div().id(("context-menu-child", ix)),
                    ix,
                    documentation_aside,
                    cx,
                )
                .child(
                    ListItem::new(ix)
                        .inset(true)
                        .spacing(self.spacing)
                        .when(selectable, |item| item.aria_role(Role::MenuItem))
                        .when(is_active_descendant(selectable), |item| {
                            item.aria_active_descendant()
                        })
                        .toggle_state(Some(ix) == self.selected_index)
                        .selectable(selectable)
                        .when(selectable, |item| {
                            item.on_click({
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
                            })
                        })
                        .child(entry_render(window, cx)),
                )
                .into_any_element()
            }
            ContextMenuItem::Submenu {
                label,
                icon,
                icon_color,
                ..
            } => self
                .render_submenu_item_trigger(
                    ix,
                    label.clone(),
                    *icon,
                    *icon_color,
                    is_active_descendant(true),
                    cx,
                )
                .into_any_element(),
        }
    }
}
