//! Draws a [`Switch`].

use gpui::{IntoElement, Role, Stateful, Styled, Toggled, Window, div, prelude::*};

use super::{Switch, SwitchLabelPosition};
use crate::{ToggleState, prelude::*, utils::is_light};

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let control = self.render_control(window, cx);
        let label = self.label.as_ref().map(|label| {
            Label::new(label.clone())
                .size(self.label_size)
                .color(self.label_color)
        });
        let (start_label, end_label) = match self.label_position {
            Some(SwitchLabelPosition::Start) => (label, None),
            Some(SwitchLabelPosition::End) => (None, label),
            None => (None, None),
        };

        h_flex()
            .id(self.id)
            .cursor_pointer()
            .gap(DynamicSpacing::Base06.rems(cx))
            .when(self.full_width, |this| this.w_full().justify_between())
            .children(start_label)
            .child(control)
            .children(end_label)
            .children(self.key_binding)
            .when_some(
                self.on_click.filter(|_| !self.disabled),
                |this, on_click| {
                    this.on_click(move |_, window, cx| {
                        on_click(&self.toggle_state.inverse(), window, cx);
                    })
                },
            )
    }
}

impl Switch {
    /// The switch without its label. It takes the focus and reports the state.
    fn render_control(&self, window: &Window, cx: &App) -> Stateful<Div> {
        let aria_label = self.aria_label.clone().or_else(|| self.label.clone());
        let aria_keyshortcuts = self
            .key_binding
            .as_ref()
            .and_then(|key_binding| key_binding.keyboard_shortcut_text(window, cx));
        let next_state = self.toggle_state.inverse();

        div()
            .id((self.id.clone(), "switch"))
            .role(Role::Switch)
            .when_some(aria_label, gpui::StatefulInteractiveElement::aria_label)
            .when_some(aria_keyshortcuts, |this, keyshortcuts| {
                this.aria_keyshortcuts(keyshortcuts)
            })
            .when_some(self.aria_description.clone(), |this, description| {
                this.aria_description(description)
            })
            .aria_toggled(match self.toggle_state {
                ToggleState::Selected => Toggled::True,
                ToggleState::Indeterminate => Toggled::Mixed,
                ToggleState::Unselected => Toggled::False,
            })
            .p(px(1.0))
            .border_2()
            .border_color(cx.theme().colors().border_transparent)
            .rounded_full()
            .when_some(
                self.tab_index.filter(|_| !self.disabled),
                |this, tab_index| {
                    this.tab_index(tab_index)
                        .focus_visible(|mut style| {
                            style.border_color = Some(cx.theme().colors().border_focused);
                            style
                        })
                        .when_some(self.on_click.clone(), |this, on_click| {
                            this.on_click(move |_, window, cx| on_click(&next_state, window, cx))
                        })
                },
            )
            .child(self.render_track(cx))
    }

    /// The track, and the thumb at one of its ends.
    fn render_track(&self, cx: &App) -> Div {
        let is_on = self.toggle_state == ToggleState::Selected;
        let base_color = cx.theme().colors().text;
        let (bg_color, border_color) = self.color.get_colors(is_on, cx);

        let hover_opacity = if is_on { 0.16 } else { 0.05 };
        let hover_opacity = if is_light(cx) {
            hover_opacity * 1.5
        } else {
            hover_opacity
        };
        let bg_hover_color = bg_color.blend(base_color.opacity(hover_opacity));

        let thumb_opacity = match (is_on, self.disabled) {
            (_, true) => 0.2,
            (true, false) => 1.0,
            (false, false) => 0.5,
        };
        let thumb = div()
            .size(DynamicSpacing::Base12.rems(cx))
            .rounded_full()
            .bg(base_color)
            .opacity(thumb_opacity);

        let group_id = format!("switch_group_{:?}", self.id);
        h_flex()
            .w(DynamicSpacing::Base32.rems(cx))
            .h(DynamicSpacing::Base20.rems(cx))
            .group(group_id.clone())
            .child(
                h_flex()
                    .when(is_on, gpui::Styled::justify_end)
                    .when(!is_on, gpui::Styled::justify_start)
                    .size_full()
                    .rounded_full()
                    .px(DynamicSpacing::Base02.px(cx))
                    .bg(bg_color)
                    .when(!self.disabled, |this| {
                        this.group_hover(group_id, |el| el.bg(bg_hover_color))
                    })
                    .border_1()
                    .border_color(border_color)
                    .child(thumb),
            )
    }
}
