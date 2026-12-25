//! How a [`Button`] is drawn.

use super::Button;
use crate::traits::animation_ext::CommonAnimationExt;
use crate::{ButtonCommon, ButtonLike, Icon, Label};
use crate::{Color, DynamicSpacing, KeybindingPosition, prelude::*};

impl RenderOnce for Button {
    #[allow(refining_impl_trait)]
    fn render(mut self, window: &mut Window, cx: &mut App) -> ButtonLike {
        let is_disabled = self.base.disabled;
        let is_selected = self.base.selected;

        let label = self
            .selected_label
            .filter(|_| is_selected)
            .unwrap_or(self.label);

        if self.base.aria_label.is_none() {
            self.base.aria_label = Some(label.clone());
        }

        // Announce the displayed keybinding to assistive technology via
        // `aria-keyshortcuts` so screen-reader users hear the same shortcut
        // sighted users see next to the button.
        if self.base.aria_keyshortcuts.is_none()
            && let Some(keyshortcuts) = self
                .key_binding
                .as_ref()
                .and_then(|key_binding| key_binding.keyboard_shortcut_text(window, cx))
        {
            self.base.aria_keyshortcuts = Some(keyshortcuts);
        }

        // A combobox's value is its visible text, so expose it as the
        // accessible value by default. This lets combobox triggers announce
        // their current selection without each caller wiring it up.
        if matches!(self.base.aria_role, Some(gpui::Role::ComboBox))
            && self.base.aria_value.is_none()
        {
            self.base.aria_value = Some(label.clone());
        }

        let label_color = if is_disabled {
            Color::Disabled
        } else if is_selected {
            self.selected_label_color.unwrap_or(Color::Selected)
        } else {
            self.label_color.unwrap_or_default()
        };
        let loading_icon_id = (self.base.id().clone(), "loading");

        self.base.child(
            h_flex()
                .when(self.truncate, |this| this.min_w_0().overflow_hidden())
                .gap(DynamicSpacing::Base04.rems(cx))
                .when_else(
                    self.loading,
                    |this| {
                        this.child(
                            Icon::new(IconName::LoadCircle)
                                .size(IconSize::Small)
                                .color(Color::Muted)
                                .with_keyed_rotate_animation(loading_icon_id, 2),
                        )
                    },
                    |this| {
                        this.when_some(self.start_icon, |this, icon| {
                            this.child(if is_disabled {
                                icon.color(Color::Disabled)
                            } else {
                                icon
                            })
                        })
                    },
                )
                .child(
                    h_flex()
                        .when(self.truncate, |this| this.min_w_0().overflow_hidden())
                        .when(
                            self.key_binding_position == KeybindingPosition::Start,
                            |this| this.flex_row_reverse(),
                        )
                        .gap(DynamicSpacing::Base06.rems(cx))
                        .justify_between()
                        .child(
                            Label::new(label)
                                .color(label_color)
                                .size(self.label_size.unwrap_or_default())
                                .when_some(self.alpha, |this, alpha| this.alpha(alpha))
                                .when(self.truncate, |this| this.truncate()),
                        )
                        .children(self.key_binding),
                )
                .when_some(self.end_icon, |this, icon| {
                    this.child(if is_disabled {
                        icon.color(Color::Disabled)
                    } else {
                        icon
                    })
                }),
        )
    }
}
