//! How an [`UpdateButton`] and its progress ring are drawn.

use super::UpdateButton;
use crate::{ButtonLike, CircularProgress, CommonAnimationExt, Tooltip, prelude::*};
use gpui::prelude::*;

const LOAD_CIRCLE_GLYPH_VIEWBOX: f32 = 16.0;

const LOAD_CIRCLE_GLYPH_STROKE_WIDTH: f32 = 1.2;

const LOAD_CIRCLE_GLYPH_RADIUS: f32 = 5.0;

impl RenderOnce for UpdateButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let border_color = if self.disabled {
            cx.theme().colors().border
        } else {
            cx.theme().colors().text.opacity(0.15)
        };

        let icon_element = if let Some(progress) = self.progress {
            let progress = progress.clamp(0.0, 1.0);
            let icon_box = IconSize::XSmall.rems().to_pixels(window.rem_size());
            let progress_color = Color::Default.color(cx);
            CircularProgress::new(progress, 1.0, icon_box, cx)
                .stroke_width(
                    icon_box * (LOAD_CIRCLE_GLYPH_STROKE_WIDTH / LOAD_CIRCLE_GLYPH_VIEWBOX),
                )
                .radius(icon_box * (LOAD_CIRCLE_GLYPH_RADIUS / LOAD_CIRCLE_GLYPH_VIEWBOX))
                .bg_color(progress_color.opacity(0.2))
                .progress_color(progress_color)
                .into_any_element()
        } else {
            let icon = Icon::new(self.icon)
                .size(IconSize::XSmall)
                .when_some(self.icon_color, |this, color| this.color(color));
            if self.icon_animate {
                icon.with_rotate_animation(2).into_any_element()
            } else {
                icon.into_any_element()
            }
        };

        let tooltip = self.tooltip;

        let button_id = ElementId::Name(self.message.clone());
        let dismiss_button_id = ElementId::Name(format!("dismiss-{}", self.message).into());

        let label_row = h_flex()
            .h_full()
            .gap_1()
            .child(icon_element)
            .child(Label::new(self.message).size(LabelSize::Small));

        h_flex()
            .mr_2()
            .rounded_sm()
            .border_1()
            .border_color(border_color)
            .child(
                ButtonLike::new(button_id)
                    .child(label_row)
                    .when_some(tooltip, |this, tooltip| this.tooltip(tooltip))
                    .disabled(self.disabled)
                    .when_some(self.on_click, |this, handler| this.on_click(handler)),
            )
            .when(self.show_dismiss, |this| {
                this.child(
                    div().border_l_1().border_color(border_color).child(
                        IconButton::new(dismiss_button_id, IconName::Close)
                            .icon_size(IconSize::Indicator)
                            .when_some(self.on_dismiss, |this, handler| this.on_click(handler))
                            .tooltip(Tooltip::text("Dismiss")),
                    ),
                )
            })
    }
}
