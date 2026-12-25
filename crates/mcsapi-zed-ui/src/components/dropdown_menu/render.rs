//! How a [`DropdownMenu`] draws its trigger and opens its menu.

use super::{DropdownMenu, DropdownStyle, LabelKind};
use crate::{ButtonLike, ContextMenu, PopoverMenu, PopoverMenuHandle, prelude::*};
use gpui::{Anchor, Role, accesskit::Action};
use std::rc::Rc;

impl RenderOnce for DropdownMenu {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // Ensure a handle exists so assistive technology can open/close the menu
        // via the Expand/Collapse accessibility actions (used by UIA on Windows
        // and AX on macOS; on Linux/AT-SPI the click action is used instead).
        let handle = self.handle.unwrap_or_default();

        // When the menu opens, move the selection to the current value (or the
        // first item) so assistive technology announces a meaningful item
        // immediately, instead of focusing the bare menu container and
        // announcing only "menu". See the ARIA menu button pattern.
        let menu_for_open = self.menu.clone();
        let popover = PopoverMenu::new((self.id.clone(), "popover"))
            .full_width(self.full_width)
            .with_handle(handle.clone())
            .on_open(Rc::new(move |window, cx| {
                menu_for_open.update(cx, |menu, cx| {
                    menu.select_toggled_or_first(window, cx);
                });
            }))
            .menu(move |_window, _cx| Some(self.menu.clone()));

        let trigger = Trigger {
            id: self.id,
            handle,
            style: match self.style {
                DropdownStyle::Solid => ButtonStyle::Filled,
                DropdownStyle::Subtle => ButtonStyle::Subtle,
                DropdownStyle::Outlined => ButtonStyle::Outlined,
                DropdownStyle::Ghost => ButtonStyle::Transparent,
            },
            size: self.trigger_size,
            full_width: self.full_width,
            disabled: self.disabled,
            tab_index: self.tab_index,
            aria_label: self.aria_label,
            aria_description: self.aria_description,
            aria_value: self.aria_value,
        };
        let popover = match (self.label, self.trigger_tooltip) {
            (LabelKind::Text(text), tooltip) => {
                let icon = self.trigger_icon.filter(|_| self.chevron);
                let button = trigger.text_button(text, icon);
                match tooltip {
                    Some(tooltip) => popover.trigger_with_tooltip(button, tooltip),
                    None => popover.trigger(button),
                }
            }
            (LabelKind::Element(element), tooltip) => {
                let button = trigger.element_button(element, self.chevron);
                match tooltip {
                    Some(tooltip) => popover.trigger_with_tooltip(button, tooltip),
                    None => popover.trigger(button),
                }
            }
        };

        popover
            .attach(self.attach.unwrap_or(Anchor::BottomRight))
            .when_some(self.offset, PopoverMenu::offset)
    }
}

/// The button that opens the menu, whatever its label is made of.
struct Trigger {
    id: ElementId,
    handle: PopoverMenuHandle<ContextMenu>,
    style: ButtonStyle,
    size: ButtonSize,
    full_width: bool,
    disabled: bool,
    tab_index: Option<isize>,
    aria_label: Option<SharedString>,
    aria_description: Option<SharedString>,
    aria_value: Option<SharedString>,
}

impl Trigger {
    fn text_button(self, text: SharedString, icon: Option<IconName>) -> Button {
        // A combobox should announce its current value (the selected option).
        // Default to the trigger's visible text label when no explicit value
        // is provided.
        let aria_value = self.aria_value.unwrap_or_else(|| text.clone());
        let expanded = self.handle.is_deployed();
        let hide_handle = self.handle.clone();

        Button::new(self.id, text)
            .on_a11y_action(Action::Expand, move |_, window, cx| {
                self.handle.show(window, cx);
            })
            .on_a11y_action(Action::Collapse, move |_, _window, cx| {
                hide_handle.hide(cx);
            })
            .aria_role(Role::ComboBox)
            .when_some(self.aria_label, Button::aria_label)
            .when_some(self.aria_description, |this, description| {
                this.aria_description(description)
            })
            .aria_value(aria_value)
            .aria_expanded(expanded)
            .style(self.style)
            .when_some(icon, |this, icon| {
                this.end_icon(Icon::new(icon).size(IconSize::XSmall).color(Color::Muted))
            })
            .when(self.full_width, FixedWidth::full_width)
            .size(self.size)
            .disabled(self.disabled)
            .when_some(self.tab_index, ButtonCommon::tab_index)
    }

    fn element_button(self, element: AnyElement, chevron: bool) -> ButtonLike {
        let expanded = self.handle.is_deployed();
        let hide_handle = self.handle.clone();

        ButtonLike::new(self.id)
            .on_a11y_action(Action::Expand, move |_, window, cx| {
                self.handle.show(window, cx);
            })
            .on_a11y_action(Action::Collapse, move |_, _window, cx| {
                hide_handle.hide(cx);
            })
            .aria_role(Role::ComboBox)
            .when_some(self.aria_label, ButtonLike::aria_label)
            .when_some(self.aria_description, |this, description| {
                this.aria_description(description)
            })
            .when_some(self.aria_value, ButtonLike::aria_value)
            .aria_expanded(expanded)
            .child(element)
            .style(self.style)
            .when(chevron, |this| {
                this.child(
                    Icon::new(IconName::ChevronUpDown)
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                )
            })
            .when(self.full_width, FixedWidth::full_width)
            .size(self.size)
            .disabled(self.disabled)
            .when_some(self.tab_index, ButtonCommon::tab_index)
    }
}
