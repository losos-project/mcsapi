//! How a [`DropdownMenu`] draws its trigger and opens its menu.

use super::{DropdownMenu, DropdownStyle, LabelKind};
use crate::{ButtonLike, PopoverMenu, prelude::*};
use gpui::{Anchor, Role};

impl RenderOnce for DropdownMenu {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let button_style = match self.style {
            DropdownStyle::Solid => ButtonStyle::Filled,
            DropdownStyle::Subtle => ButtonStyle::Subtle,
            DropdownStyle::Outlined => ButtonStyle::Outlined,
            DropdownStyle::Ghost => ButtonStyle::Transparent,
        };

        let full_width = self.full_width;
        let trigger_size = self.trigger_size;
        // Ensure a handle exists so assistive technology can open/close the menu
        // via the Expand/Collapse accessibility actions (used by UIA on Windows
        // and AX on macOS; on Linux/AT-SPI the click action is used instead).
        let handle = self.handle.unwrap_or_default();
        let expanded = handle.is_deployed();

        // A combobox should announce its current value (the selected option).
        // Default to the trigger's visible text label when no explicit value
        // is provided.
        let aria_value = self.aria_value.clone().or_else(|| match &self.label {
            LabelKind::Text(text) => Some(text.clone()),
            LabelKind::Element(_) => None,
        });
        let aria_description = self.aria_description.clone();

        let a11y_actions = |button: Button| {
            let show_handle = handle.clone();
            let hide_handle = handle.clone();
            button
                .on_a11y_action(gpui::accesskit::Action::Expand, move |_, window, cx| {
                    show_handle.show(window, cx);
                })
                .on_a11y_action(gpui::accesskit::Action::Collapse, move |_, _window, cx| {
                    hide_handle.hide(cx);
                })
        };
        let a11y_actions_element = |button: ButtonLike| {
            let show_handle = handle.clone();
            let hide_handle = handle.clone();
            button
                .on_a11y_action(gpui::accesskit::Action::Expand, move |_, window, cx| {
                    show_handle.show(window, cx);
                })
                .on_a11y_action(gpui::accesskit::Action::Collapse, move |_, _window, cx| {
                    hide_handle.hide(cx);
                })
        };

        let (text_button, element_button) = match self.label {
            LabelKind::Text(text) => (
                Some(
                    a11y_actions(Button::new(self.id.clone(), text))
                        .aria_role(Role::ComboBox)
                        .when_some(self.aria_label, |this, label| this.aria_label(label))
                        .when_some(aria_description, |this, description| {
                            this.aria_description(description)
                        })
                        .when_some(aria_value, |this, value| this.aria_value(value))
                        .aria_expanded(expanded)
                        .style(button_style)
                        .when_some(self.trigger_icon.filter(|_| self.chevron), |this, icon| {
                            this.end_icon(
                                Icon::new(icon).size(IconSize::XSmall).color(Color::Muted),
                            )
                        })
                        .when(full_width, |this| this.full_width())
                        .size(trigger_size)
                        .disabled(self.disabled)
                        .when_some(self.tab_index, |this, tab_index| this.tab_index(tab_index)),
                ),
                None,
            ),
            LabelKind::Element(element) => (
                None,
                Some(
                    a11y_actions_element(ButtonLike::new(self.id.clone()))
                        .aria_role(Role::ComboBox)
                        .when_some(self.aria_label, |this, label| this.aria_label(label))
                        .when_some(aria_description, |this, description| {
                            this.aria_description(description)
                        })
                        .when_some(aria_value, |this, value| this.aria_value(value))
                        .aria_expanded(expanded)
                        .child(element)
                        .style(button_style)
                        .when(self.chevron, |this| {
                            this.child(
                                Icon::new(IconName::ChevronUpDown)
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted),
                            )
                        })
                        .when(full_width, |this| this.full_width())
                        .size(trigger_size)
                        .disabled(self.disabled)
                        .when_some(self.tab_index, |this, tab_index| this.tab_index(tab_index)),
                ),
            ),
        };

        // When the menu opens, move the selection to the current value (or the
        // first item) so assistive technology announces a meaningful item
        // immediately, instead of focusing the bare menu container and
        // announcing only "menu". See the ARIA menu button pattern.
        let menu_for_open = self.menu.clone();
        let mut popover = PopoverMenu::new((self.id.clone(), "popover"))
            .full_width(self.full_width)
            .with_handle(handle)
            .on_open(std::rc::Rc::new(move |window, cx| {
                menu_for_open.update(cx, |menu, cx| {
                    menu.select_toggled_or_first(window, cx);
                });
            }))
            .menu(move |_window, _cx| Some(self.menu.clone()));

        popover = match (text_button, element_button, self.trigger_tooltip) {
            (Some(text_button), None, Some(tooltip)) => {
                popover.trigger_with_tooltip(text_button, tooltip)
            }
            (Some(text_button), None, None) => popover.trigger(text_button),
            (None, Some(element_button), Some(tooltip)) => {
                popover.trigger_with_tooltip(element_button, tooltip)
            }
            (None, Some(element_button), None) => popover.trigger(element_button),
            _ => popover,
        };

        popover
            .attach(match self.attach {
                Some(attach) => attach,
                None => Anchor::BottomRight,
            })
            .when_some(self.offset, |this, offset| this.offset(offset))
    }
}
