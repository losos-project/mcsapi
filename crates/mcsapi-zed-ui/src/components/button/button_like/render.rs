//! How a [`ButtonLike`] is drawn.

use super::{ButtonLike, ButtonLikeRounding};
use crate::{DynamicSpacing, prelude::*};
use gpui::{CursorStyle, Role, Stateful, StyleRefinement, Toggled};
use std::mem;

impl RenderOnce for ButtonLike {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let button = mem::replace(&mut self.base, div())
            .h_flex()
            .id(self.id.clone());
        let button = self.with_accessibility(button);
        let button = self.with_focus(button).font_ui(cx).group("").flex_none();
        let button = self.with_shape(button, cx);
        let button = self.with_colors(button, cx);
        self.with_clicks_and_tooltips(button)
            .children(self.children)
    }
}

impl ButtonLike {
    fn is_outlined(&self) -> bool {
        matches!(
            self.style,
            ButtonStyle::Outlined | ButtonStyle::OutlinedGhost | ButtonStyle::OutlinedCustom(_)
        )
    }

    /// Reports the role, the state and the actions of the button to assistive technology.
    fn with_accessibility(&mut self, button: Stateful<Div>) -> Stateful<Div> {
        let button = button
            .role(self.aria_role.unwrap_or(Role::Button))
            .when_some(
                self.aria_label.take(),
                gpui::StatefulInteractiveElement::aria_label,
            )
            .when_some(self.aria_keyshortcuts.take(), |this, keyshortcuts| {
                this.aria_keyshortcuts(keyshortcuts)
            })
            .when_some(self.aria_description.take(), |this, description| {
                this.aria_description(description)
            })
            .when_some(
                self.aria_value.take(),
                gpui::StatefulInteractiveElement::aria_value,
            )
            .when_some(self.aria_expanded, |this, expanded| {
                this.aria_expanded(expanded)
            })
            .when_some(self.toggled, |this, toggled| {
                this.aria_toggled(if toggled {
                    Toggled::True
                } else {
                    Toggled::False
                })
            });

        mem::take(&mut self.a11y_actions)
            .into_iter()
            .fold(button, |button, (action, listener)| {
                button.on_a11y_action(action, listener)
            })
    }

    fn with_focus(&mut self, button: Stateful<Div>) -> Stateful<Div> {
        button
            .when_some(self.tab_index, |this, tab_index| {
                // Keep an already-focused button registered so disabling it does not
                // move focus outside the view.
                this.tab_index(tab_index).tab_stop(!self.disabled)
            })
            .when_some(self.focus_handle.take(), |this, focus_handle| {
                this.track_focus(&focus_handle)
            })
    }

    /// Gives the button its size, its corners and the space around its children.
    fn with_shape(&self, button: Stateful<Div>, cx: &App) -> Stateful<Div> {
        button
            .h(self.height.unwrap_or(self.size.rems().into()))
            .when_some(self.width, |this, width| {
                this.w(width).justify_center().text_center()
            })
            .when(self.is_outlined(), gpui::Styled::border_1)
            .when_some(self.rounding, |this, ButtonLikeRounding(corners)| {
                this.when(corners.top_left, gpui::Styled::rounded_tl_sm)
                    .when(corners.top_right, gpui::Styled::rounded_tr_sm)
                    .when(corners.bottom_right, gpui::Styled::rounded_br_sm)
                    .when(corners.bottom_left, gpui::Styled::rounded_bl_sm)
            })
            .gap(DynamicSpacing::Base04.rems(cx))
            .map(|this| match self.size {
                ButtonSize::Large | ButtonSize::Medium => this.px(DynamicSpacing::Base08.rems(cx)),
                ButtonSize::Default | ButtonSize::Compact => {
                    this.px(DynamicSpacing::Base04.rems(cx))
                }
                ButtonSize::None => this.px_px(),
            })
    }

    /// Colours the button at rest, under the pointer, in focus and while pressed.
    fn with_colors(&self, button: Stateful<Div>, cx: &mut App) -> Stateful<Div> {
        let style = self
            .selected_style
            .filter(|_| self.selected)
            .unwrap_or(self.style);
        let active_background = self
            .active_background
            .unwrap_or_else(|| style.active(cx).background);

        button
            .border_color(style.enabled(self.layer, cx).border_color)
            .bg(style.enabled(self.layer, cx).background)
            .when(self.disabled, |this| {
                if self.cursor_style == CursorStyle::PointingHand {
                    this.cursor_not_allowed()
                } else {
                    this.cursor(self.cursor_style)
                }
            })
            .when(!self.disabled, |this| {
                let hovered_style = style.hovered(self.layer, cx);
                let hover_background = self.hover_background.unwrap_or(hovered_style.background);
                let focus_color = |refinement: StyleRefinement| refinement.bg(hover_background);

                this.cursor(self.cursor_style)
                    .hover(focus_color)
                    .map(|this| {
                        if self.is_outlined() {
                            this.focus_visible(|s| {
                                s.border_color(cx.theme().colors().border_focused)
                            })
                        } else {
                            this.focus_visible(focus_color)
                        }
                    })
                    .active(|active| active.bg(active_background))
            })
    }
}
