//! How a [`ThreadItem`] row is drawn.

mod icon;
mod metadata;

use super::{AgentThreadStatus, ThreadItem};
use crate::{GradientFade, HighlightedLabel, Tooltip, prelude::*};
use gpui::{Animation, AnimationExt, MouseButton, WindowBackgroundAppearance, pulsating_between};
use icon::render_status_tooltip;
use std::mem;
use std::time::Duration;

impl RenderOnce for ThreadItem {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.theme().colors();
        let raw_bg = self.base_bg.unwrap_or(color.surface_background);
        // The fade gradient paints a solid color over the title to blend it into
        // the row background, but a transparent window has no opaque surface to
        // fade into, so it renders as a visible patch; truncate the title instead.
        let opaque_window = cx.theme().window_background_appearance()
            == WindowBackgroundAppearance::Opaque
            && raw_bg.a >= 1.0;
        let apparent_bg = color.background.blend(raw_bg);

        let base_bg = if self.selected {
            apparent_bg.blend(color.ghost_element_selected)
        } else {
            apparent_bg
        };

        let hover_bg = apparent_bg.blend(color.ghost_element_hover);
        let active_bg = apparent_bg.blend(color.ghost_element_active);

        let gradient_overlay = GradientFade::new(base_bg, hover_bg, active_bg)
            .width(px(64.0))
            .right(px(-10.0))
            .gradient_stop(0.7)
            .group_name("thread-item");

        let separator_color = Color::Custom(color.text_muted.opacity(0.4));
        let icon = self.render_icon();
        let title_label = self.render_title(opaque_window);
        let metadata = self.render_metadata(separator_color, cx);

        let show_tooltip = matches!(
            self.status,
            AgentThreadStatus::Error | AgentThreadStatus::WaitingForConfirmation
        );

        v_flex()
            .id(self.id.clone())
            .cursor_pointer()
            .group("thread-item")
            .relative()
            .flex_shrink_0()
            .overflow_hidden()
            .w_full()
            .py_1()
            .px_1p5()
            .when(self.selected, |s| s.bg(color.ghost_element_selected))
            .border_1()
            .border_r_2()
            .border_color(gpui::transparent_black())
            .when(self.focused, |s| s.border_color(color.panel_focused_border))
            .when(self.rounded, |s| s.rounded_sm())
            .hover(|s| s.bg(color.ghost_element_hover))
            .active(|s| s.bg(color.ghost_element_active))
            .on_hover(self.on_hover)
            .child(
                h_flex()
                    .min_w_0()
                    .w_full()
                    .h_6()
                    .gap_2()
                    .justify_between()
                    .child(
                        h_flex()
                            .id("content")
                            .min_w_0()
                            .flex_1()
                            .gap_1p5()
                            .child(icon)
                            .child(title_label),
                    )
                    .when(self.is_truncated && opaque_window, |this| {
                        this.child(gradient_overlay)
                    })
                    .when(self.hovered, |this| {
                        this.when_some(self.action_slot, |this, slot| {
                            this.child(
                                h_flex()
                                    .relative()
                                    .when(opaque_window, |this| {
                                        this.child(
                                            GradientFade::new(base_bg, hover_bg, active_bg)
                                                .width(px(120.0))
                                                .right(px(8.))
                                                .gradient_stop(0.90)
                                                .group_name("thread-item"),
                                        )
                                    })
                                    .child(
                                        h_flex()
                                            .pr_1p5()
                                            .child(slot)
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            }),
                                    ),
                            )
                        })
                    }),
            )
            .children(metadata)
            .when(show_tooltip, |this| {
                let status = self.status;
                this.tooltip(Tooltip::element(move |_, _| render_status_tooltip(status)))
            })
            .when_some(self.on_click, |this, on_click| this.on_click(on_click))
    }
}

impl ThreadItem {
    fn render_title(&mut self, opaque_window: bool) -> AnyElement {
        let title = self.title.clone();
        let highlight_positions = mem::take(&mut self.highlight_positions);

        if let Some(title_slot) = self.title_slot.take() {
            title_slot
        } else if self.title_generating {
            Label::new(title)
                .color(Color::Muted)
                .when(!opaque_window, |label| label.truncate())
                .with_animation(
                    "generating-title",
                    Animation::new(Duration::from_secs(2))
                        .repeat()
                        .with_easing(pulsating_between(0.4, 0.8)),
                    |label, delta| label.alpha(delta),
                )
                .into_any_element()
        } else if highlight_positions.is_empty() {
            Label::new(title)
                .when_some(self.title_label_color, |label, color| label.color(color))
                .when(!opaque_window, |label| label.truncate())
                .into_any_element()
        } else {
            HighlightedLabel::new(title, highlight_positions)
                .when_some(self.title_label_color, |label, color| label.color(color))
                .when(!opaque_window, |label| label.truncate())
                .into_any_element()
        }
    }
}
