//! How a [`ChoiceCard`] and its radio dot are drawn.

use super::{ChoiceCard, ChoiceCardKind};
use crate::{Checkbox, ToggleState, prelude::*};
use gpui::{BorderStyle, Corners, Edges, Hsla, Role, Toggled, canvas, quad};

impl ChoiceCard {
    fn render_radio_indicator(is_selected: bool, border_color: Hsla, background: Hsla) -> Div {
        // Sharing the checkbox slot size keeps radio and checkbox labels aligned.
        div()
            .size(Checkbox::container_size())
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div().size_3().flex_none().child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, (), window, cx| {
                            let bounds = window.pixel_snap_bounds(bounds);
                            let radius = bounds.size.width.min(bounds.size.height) / 2.;
                            window.paint_quad(quad(
                                bounds,
                                Corners::all(radius),
                                background,
                                Edges::all(px(1.)),
                                border_color,
                                BorderStyle::Solid,
                            ));

                            if is_selected {
                                // Equal whole-device-pixel insets keep both circles concentric
                                // when their independently rounded diameters would have different parity.
                                let scale_factor = window.scale_factor();
                                let inset =
                                    px((f32::from(radius) * scale_factor / 2.).round()
                                        / scale_factor);
                                let dot_bounds = bounds.dilate(-inset);
                                window.paint_quad(quad(
                                    dot_bounds,
                                    Corners::all(
                                        dot_bounds.size.width.min(dot_bounds.size.height) / 2.,
                                    ),
                                    Color::Accent.color(cx),
                                    Edges::default(),
                                    Hsla::transparent_black(),
                                    BorderStyle::Solid,
                                ));
                            }
                        },
                    )
                    .size_full(),
                ),
            )
    }
}

impl RenderOnce for ChoiceCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors();
        let border_color = if self.invalid {
            Color::Error.color(cx)
        } else {
            colors.border.opacity(0.8)
        };
        let focused_border_color = colors.border_focused;
        let editor_background = colors.editor_background;
        let (background, hover_background) = if self.is_selected {
            let accent = Color::Accent.color(cx);
            (
                editor_background.blend(accent.opacity(0.08)),
                editor_background.blend(accent.opacity(0.1)),
            )
        } else {
            (
                editor_background,
                colors
                    .element_background
                    .blend(colors.editor_foreground.opacity(0.025)),
            )
        };

        let (role, indicator) = match self.kind {
            ChoiceCardKind::Radio => (
                Role::RadioButton,
                Self::render_radio_indicator(self.is_selected, border_color, editor_background)
                    .into_any_element(),
            ),
            ChoiceCardKind::Checkbox => {
                let checkbox_state = if self.is_selected {
                    ToggleState::Selected
                } else {
                    ToggleState::Unselected
                };
                (
                    Role::CheckBox,
                    div()
                        .child(Checkbox::new((self.id.clone(), "checkbox"), checkbox_state))
                        .into_any_element(),
                )
            }
        };

        h_flex()
            .id(self.id)
            .role(role)
            .aria_label(self.label.clone())
            .when_some(self.description.clone(), |this, description| {
                this.aria_description(description)
            })
            .aria_toggled(if self.is_selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .w_full()
            .min_h(rems_from_px(28_f32))
            .items_start()
            .gap_1p5()
            .rounded_sm()
            .border_1()
            .border_color(border_color.opacity(0.5))
            .bg(background)
            .px_2()
            .py_1()
            .hover(move |this| this.bg(hover_background))
            .focus_visible(move |this| this.border_color(focused_border_color))
            .when_some(self.on_click, |this, on_click| {
                this.tab_index(0).cursor_pointer().on_click(on_click)
            })
            .child(indicator)
            .child(
                v_flex()
                    .min_w_0()
                    .flex_1()
                    .gap_0p5()
                    .child(Label::new(self.label).size(LabelSize::Small))
                    .when_some(self.description, |this, description| {
                        this.child(
                            Label::new(description)
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        )
                    }),
            )
    }
}
