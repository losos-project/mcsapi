//! Draws a [`ListItem`].

use gpui::{MouseButton, Stateful, Toggled};
use mcsapi_nearest::Nearest;

use super::{DockSide, ListItem, ListItemSpacing};
use crate::prelude::*;

impl RenderOnce for ListItem {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let indent_level: f32 = self.indent_level.nearest();
        let indent = indent_level * self.indent_step_size;
        let row = self.render_row(indent, cx);

        h_flex()
            .id(self.id.clone())
            .when_some(self.group_name.take(), gpui::InteractiveElement::group)
            .w_full()
            .when_some(self.height, gpui::Styled::h)
            .relative()
            .map(|this| {
                if self.shape.inset {
                    // When an item is inset draw the indent spacing outside of the item
                    this.ml(indent).px(DynamicSpacing::Base04.rems(cx))
                } else {
                    let this = self.with_focus_border(this, cx);
                    let this = self.with_dock_border(this);
                    self.with_backgrounds(this, cx).when(
                        self.reacts() && self.shape.outlined,
                        gpui::Styled::rounded_sm,
                    )
                }
            })
            .when(self.shape.rounded, gpui::Styled::rounded_sm)
            .when_some(self.on_hover.take(), |this, on_hover| {
                this.on_hover(on_hover)
            })
            .child(row)
    }
}

impl ListItem {
    /// Whether the item changes its background under the pointer and when it is selected.
    fn reacts(&self) -> bool {
        self.state.selectable && !self.state.disabled
    }

    /// The item itself: its slots and its children, with the handlers.
    fn render_row(&mut self, indent: Pixels, cx: &App) -> Stateful<Div> {
        let row = self
            .with_accessibility(h_flex().id("inner_list_item"))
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
            .map(|this| {
                if self.shape.inset {
                    let this = self.with_focus_border(this, cx);
                    self.with_backgrounds(this, cx).rounded_sm()
                } else {
                    // When an item is not inset draw the indent spacing inside of the item
                    this.ml(indent)
                }
            })
            .when(self.shape.outlined, |this| {
                this.border_1()
                    .border_color(cx.theme().colors().border)
                    .rounded_sm()
                    .overflow_hidden()
            });

        self.with_handlers(row)
            .children(self.render_disclosure())
            .child(self.render_content(cx))
            .when(self.end_slot.is_some(), gpui::Styled::justify_between)
            .children(self.render_end_slot())
    }

    /// The accessible role/label live on the inner element, alongside the click handler, so
    /// assistive technology reports one actionable node (e.g. a menu item) rather than an inert
    /// container.
    fn with_accessibility(&mut self, row: Stateful<Div>) -> Stateful<Div> {
        let has_role = self.aria.role.is_some();
        let toggled = self.aria.checked.or(self.toggle).map(Toggled::from);

        row.when_some(self.aria.role, gpui::StatefulInteractiveElement::role)
            .when(
                has_role && self.aria.active_descendant,
                gpui::StatefulInteractiveElement::aria_active_descendant,
            )
            .when_some(
                self.aria.label.take(),
                gpui::StatefulInteractiveElement::aria_label,
            )
            .when_some(self.aria.keyshortcuts.take(), |this, keyshortcuts| {
                this.aria_keyshortcuts(keyshortcuts)
            })
            .when(has_role, |this| {
                this.aria_selected(self.state.selected)
                    .when_some(toggled, gpui::StatefulInteractiveElement::aria_toggled)
            })
    }

    fn with_focus_border(&self, this: Stateful<Div>, cx: &App) -> Stateful<Div> {
        this.when_some(self.focused, |this, focused| {
            this.border_1()
                .when(focused && !self.state.disabled, |this| {
                    this.border_color(cx.theme().colors().border_focused)
                })
        })
    }

    /// Makes the border thicker on the side of the window that the list is docked to.
    fn with_dock_border(&self, this: Stateful<Div>) -> Stateful<Div> {
        match self.dock.filter(|_| self.focused.is_some()) {
            Some(DockSide::Left) => this.border_l_2(),
            Some(DockSide::Right) => this.border_r_2(),
            None => this,
        }
    }

    fn with_backgrounds(&self, this: Stateful<Div>, cx: &App) -> Stateful<Div> {
        this.when(self.reacts(), |this| {
            this.hover(|style| style.bg(cx.theme().colors().ghost_element_hover))
                .active(|style| style.bg(cx.theme().colors().ghost_element_active))
                .when(self.state.selected, |this| {
                    this.bg(cx.theme().colors().ghost_element_selected)
                })
        })
    }

    fn with_handlers(&mut self, row: Stateful<Div>) -> Stateful<Div> {
        row.when_some(
            self.on_click.take().filter(|_| !self.state.disabled),
            |this, on_click| this.cursor_pointer().on_click(on_click),
        )
        .when_some(
            self.on_secondary_mouse_down.take(),
            |this, on_mouse_down| this.on_mouse_down(MouseButton::Right, on_mouse_down),
        )
        .when_some(self.tooltip.take(), |this, tooltip| this.tooltip(tooltip))
    }
}
