//! How a [`ToggleButtonGroup`] lays out and draws its buttons.

use super::{
    ButtonBuilder, ButtonConfiguration, ToggleButtonGroup, ToggleButtonGroupSize,
    ToggleButtonGroupStyle, ToggleButtonPosition,
};
use crate::{ButtonLike, TintColor, prelude::*};
use gpui::Edges;
use mcsapi_nearest::Nearest;

impl<T: ButtonBuilder, const COLS: usize, const ROWS: usize> RenderOnce
    for ToggleButtonGroup<T, COLS, ROWS>
{
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = GroupLook {
            group_name: self.group_name.clone(),
            style: self.style,
            size: self.size,
            label_size: self.label_size,
            fills_width: !self.auto_width,
            selected_index: self.selected_index,
            tab_index: self.tab_index,
        };
        let border_color = cx.theme().colors().border.opacity(0.6);
        let has_border = self.style != ToggleButtonGroupStyle::Transparent;

        v_flex()
            .map(|this| {
                if let Some(width) = self.group_width {
                    this.w(width)
                } else if self.auto_width {
                    this
                } else {
                    this.w_full()
                }
            })
            .rounded_md()
            .overflow_hidden()
            .map(|this| {
                if has_border {
                    this.border_1().border_color(border_color)
                } else {
                    this.gap_px()
                }
            })
            .children(self.rows.into_iter().enumerate().map(|(row_index, row)| {
                let last_row = row_index == ROWS - 1;
                h_flex()
                    .when(!has_border, gpui::Styled::gap_px)
                    .when(has_border && !last_row, |this| {
                        this.border_b_1().border_color(border_color)
                    })
                    .children(row.into_iter().enumerate().map(|(col_index, button)| {
                        let last_column = col_index == COLS - 1;
                        let position = ToggleButtonPosition(Edges {
                            top: row_index == 0,
                            right: last_column,
                            bottom: last_row,
                            left: col_index == 0,
                        });
                        div()
                            .when(has_border && !last_column, |this| {
                                this.border_r_1().border_color(border_color)
                            })
                            .when(!self.auto_width, |this| this.w(Self::button_width()))
                            .overflow_hidden()
                            .child(look.button(
                                button.into_configuration(),
                                row_index * COLS + col_index,
                                position,
                            ))
                    }))
            }))
    }
}

/// What every button of a group draws itself with.
struct GroupLook {
    group_name: SharedString,
    style: ToggleButtonGroupStyle,
    size: ToggleButtonGroupSize,
    label_size: LabelSize,
    fills_width: bool,
    selected_index: usize,
    tab_index: Option<isize>,
}

impl GroupLook {
    fn button(
        &self,
        button: ButtonConfiguration,
        index: usize,
        position: ToggleButtonPosition,
    ) -> ButtonLike {
        let selected = index == self.selected_index || button.selected;

        ButtonLike::new((self.group_name.clone(), index))
            .when(self.fills_width, FixedWidth::full_width)
            .rounding(Some(position.to_rounding()))
            .when_some(self.tab_index, |this, tab_index| {
                let offset: isize = index.nearest();
                this.tab_index(tab_index + offset)
            })
            .when(selected, |this| {
                this.toggle_state(true)
                    .selected_style(ButtonStyle::Tinted(TintColor::Accent))
            })
            .when(self.style == ToggleButtonGroupStyle::Filled, |this| {
                this.style(ButtonStyle::Filled)
            })
            .map(|this| match self.size {
                ToggleButtonGroupSize::Default => this,
                ToggleButtonGroupSize::Medium => this.size(ButtonSize::Medium),
                ToggleButtonGroupSize::Large => this.size(ButtonSize::Large),
                ToggleButtonGroupSize::Custom(height) => this.height(height.into()),
            })
            .child(self.content(button.label, button.icon, selected))
            .when_some(button.tooltip, |this, tooltip| {
                this.tooltip(move |window, cx| tooltip(window, cx))
            })
            .on_click(button.on_click)
    }

    fn content(&self, label: SharedString, icon: Option<IconName>, selected: bool) -> Div {
        let icon_color = if selected {
            Color::Accent
        } else {
            Color::Muted
        };

        h_flex()
            .w_full()
            .px_2()
            .gap_1p5()
            .justify_center()
            .flex_none()
            .when_some(icon, |this, icon| {
                this.py_2()
                    .child(Icon::new(icon).size(IconSize::XSmall).color(icon_color))
            })
            .child(
                Label::new(label)
                    .size(self.label_size)
                    .when(selected, |this| this.color(Color::Accent)),
            )
    }
}
