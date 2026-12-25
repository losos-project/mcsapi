//! Draws a [`ListItem`].

use gpui::MouseButton;

use super::{DockSide, EndSlotVisibility, ListItem, ListItemSpacing};
use crate::{Disclosure, prelude::*};

impl RenderOnce for ListItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        h_flex()
            .id(self.id)
            .when_some(self.group_name, gpui::InteractiveElement::group)
            .w_full()
            .when_some(self.height, gpui::Styled::h)
            .relative()
            // When an item is inset draw the indent spacing outside of the item
            .when(self.inset, |this| {
                this.ml(self.indent_level as f32 * self.indent_step_size)
                    .px(DynamicSpacing::Base04.rems(cx))
            })
            .when(!self.inset, |this| {
                this.when_some(self.focused, |this, focused| {
                    this.border_1()
                        .when_some(self.dock, |this, dock| match dock {
                            DockSide::Left => this.border_l_2(),
                            DockSide::Right => this.border_r_2(),
                        })
                        .when(focused && !self.disabled, |this| {
                            this.border_color(cx.theme().colors().border_focused)
                        })
                })
                .when(self.selectable && !self.disabled, |this| {
                    this.hover(|style| style.bg(cx.theme().colors().ghost_element_hover))
                        .active(|style| style.bg(cx.theme().colors().ghost_element_active))
                        .when(self.outlined, gpui::Styled::rounded_sm)
                        .when(self.selected, |this| {
                            this.bg(cx.theme().colors().ghost_element_selected)
                        })
                })
            })
            .when(self.rounded, gpui::Styled::rounded_sm)
            .when_some(self.on_hover, |this, on_hover| this.on_hover(on_hover))
            .child(
                h_flex()
                    .id("inner_list_item")
                    // The accessible role/label live here, alongside the click
                    // handler, so assistive technology reports one actionable
                    // node (e.g. a menu item) rather than an inert container.
                    .when_some(self.aria_role, gpui::StatefulInteractiveElement::role)
                    .when(
                        self.aria_role.is_some() && self.aria_active_descendant,
                        gpui::StatefulInteractiveElement::aria_active_descendant,
                    )
                    .when_some(
                        self.aria_label,
                        gpui::StatefulInteractiveElement::aria_label,
                    )
                    .when_some(self.aria_keyshortcuts, |this, keyshortcuts| {
                        this.aria_keyshortcuts(keyshortcuts)
                    })
                    .when(self.aria_role.is_some(), |this| {
                        this.aria_selected(self.selected).when_some(
                            self.aria_checked.or(self.toggle),
                            |this, toggled| {
                                this.aria_toggled(if toggled {
                                    gpui::Toggled::True
                                } else {
                                    gpui::Toggled::False
                                })
                            },
                        )
                    })
                    .group("list_item")
                    .w_full()
                    .relative()
                    .gap_1()
                    .px(DynamicSpacing::Base06.rems(cx))
                    .map(|this| match self.spacing {
                        ListItemSpacing::Dense => this,
                        ListItemSpacing::ExtraDense => this.py_neg_px(),
                        ListItemSpacing::Sparse => this.py_1(),
                    })
                    .when(self.inset, |this| {
                        this.when_some(self.focused, |this, focused| {
                            if focused && !self.disabled {
                                this.border_1()
                                    .border_color(cx.theme().colors().border_focused)
                            } else {
                                this.border_1()
                            }
                        })
                        .when(self.selectable && !self.disabled, |this| {
                            this.hover(|style| style.bg(cx.theme().colors().ghost_element_hover))
                                .active(|style| style.bg(cx.theme().colors().ghost_element_active))
                                .when(self.selected, |this| {
                                    this.bg(cx.theme().colors().ghost_element_selected)
                                })
                        })
                    })
                    .when_some(
                        self.on_click.filter(|_| !self.disabled),
                        |this, on_click| this.cursor_pointer().on_click(on_click),
                    )
                    .when(self.outlined, |this| {
                        this.border_1()
                            .border_color(cx.theme().colors().border)
                            .rounded_sm()
                            .overflow_hidden()
                    })
                    .when_some(self.on_secondary_mouse_down, |this, on_mouse_down| {
                        this.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            (on_mouse_down)(event, window, cx);
                        })
                    })
                    .when_some(self.tooltip, |this, tooltip| this.tooltip(tooltip))
                    .map(|this| {
                        if self.inset {
                            this.rounded_sm()
                        } else {
                            // When an item is not inset draw the indent spacing inside of the item
                            this.ml(self.indent_level as f32 * self.indent_step_size)
                        }
                    })
                    .children(self.toggle.map(|is_open| {
                        div()
                            .flex()
                            .absolute()
                            .left(rems(-1.))
                            .when(is_open && !self.always_show_disclosure_icon, |this| {
                                this.visible_on_hover("")
                            })
                            .child(
                                Disclosure::new("toggle", is_open)
                                    .on_toggle_expanded(self.on_toggle),
                            )
                    }))
                    .child(
                        h_flex()
                            .flex_grow_1()
                            .flex_shrink_0()
                            .flex_basis(relative(0.25))
                            .gap(DynamicSpacing::Base06.rems(cx))
                            .map(|list_content| {
                                if self.overflow_x {
                                    list_content
                                } else {
                                    list_content.overflow_hidden()
                                }
                            })
                            .children(self.start_slot)
                            .children(self.children),
                    )
                    .when(self.end_slot.is_some(), gpui::Styled::justify_between)
                    .map(|this| match self.end_slot_visibility {
                        EndSlotVisibility::Always if let Some(end_slot) = self.end_slot => {
                            this.child(h_flex().flex_shrink_1().overflow_hidden().child(end_slot))
                        }
                        EndSlotVisibility::OnHover if let Some(end_slot) = self.end_slot => this
                            .child(
                                h_flex()
                                    .flex_shrink_1()
                                    .overflow_hidden()
                                    .visible_on_hover("list_item")
                                    .child(end_slot),
                            ),
                        EndSlotVisibility::SwapOnHover(hover_slot) => this.child(
                            h_flex()
                                .relative()
                                .flex_shrink_1()
                                .child(h_flex().visible_on_hover("list_item").child(hover_slot))
                                .when_some(self.end_slot, |this, end_slot| {
                                    this.child(
                                        h_flex()
                                            .absolute()
                                            .inset_0()
                                            .justify_end()
                                            .overflow_hidden()
                                            .group_hover("list_item", gpui::Styled::invisible)
                                            .child(end_slot),
                                    )
                                }),
                        ),
                        _ => this,
                    }),
            )
    }
}
