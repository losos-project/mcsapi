//! Draws a [`TreeViewItem`].

use gpui::{MouseButton, Role};

use super::TreeViewItem;
use crate::{Disclosure, prelude::*};

impl RenderOnce for TreeViewItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected_bg = cx.theme().colors().element_active.opacity(0.5);

        let transparent_border = cx.theme().colors().border.opacity(0.);
        let selected_border = cx.theme().colors().border.opacity(0.4);
        let focused_border = cx.theme().colors().border_focused;

        let item_size = rems_from_px(28_f32);
        let indentation_line = h_flex()
            .h(item_size)
            .w(px(22.))
            .flex_none()
            .justify_center()
            .child(
                div()
                    .w_px()
                    .h_full()
                    .bg(cx.theme().colors().border.opacity(0.5)),
            );

        let aria_label = self.label.clone();
        let root_item = self.root_item;
        let expanded = self.expansion.expanded;
        let selected = self.state.selected;

        h_flex()
            .id(self.id)
            .when_some(self.group_name, gpui::InteractiveElement::group)
            .w_full()
            .child(
                h_flex()
                    .id("inner_tree_view_item")
                    // The accessible role and state live on this element
                    // because it also carries the click handler and focus, so
                    // assistive technology reports a single actionable tree
                    // item rather than an inert container.
                    .role(Role::TreeItem)
                    .aria_label(aria_label)
                    .aria_selected(selected)
                    .aria_level(if root_item { 1 } else { 2 })
                    .when(root_item, |this| this.aria_expanded(expanded))
                    .cursor_pointer()
                    .size_full()
                    .h(item_size)
                    .pl_0p5()
                    .pr_1()
                    .gap_2()
                    .rounded_sm()
                    .border_1()
                    .border_color(transparent_border)
                    .focus_visible(|s| s.border_color(focused_border))
                    .when(self.state.selected, |this| {
                        this.border_color(selected_border).bg(selected_bg)
                    })
                    .hover(|s| s.bg(cx.theme().colors().element_hover))
                    .map(|this| {
                        let label = self.label;

                        if self.root_item {
                            this.child(
                                Disclosure::new("toggle", self.expansion.expanded)
                                    .when_some(self.on_toggle.clone(), |disclosure, on_toggle| {
                                        disclosure.on_toggle_expanded(on_toggle)
                                    })
                                    .opened_icon(IconName::ChevronDown)
                                    .closed_icon(IconName::ChevronRight),
                            )
                            .child(
                                Label::new(label)
                                    .when(!self.state.selected, |this| this.color(Color::Muted)),
                            )
                        } else {
                            this.child(indentation_line).child(
                                h_flex()
                                    .id("nested_inner_tree_view_item")
                                    .w_full()
                                    .flex_grow_1()
                                    .child(Label::new(label).when(!self.state.selected, |this| {
                                        this.color(Color::Muted)
                                    })),
                            )
                        }
                    })
                    .when_some(self.focus_handle, |this, handle| this.track_focus(&handle))
                    .when_some(self.tab_index, gpui::InteractiveElement::tab_index)
                    .when_some(self.on_hover, |this, on_hover| this.on_hover(on_hover))
                    .when_some(
                        self.on_click.filter(|_| !self.state.disabled),
                        |this, on_click| this.on_click(on_click),
                    )
                    .when_some(self.on_secondary_mouse_down, |this, on_mouse_down| {
                        this.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            (on_mouse_down)(event, window, cx);
                        })
                    })
                    .when_some(self.tooltip, |this, tooltip| this.tooltip(tooltip)),
            )
    }
}
