mod item;
mod preview;
mod render;

pub use item::*;

use crate::{ButtonLikeRounding, prelude::*};
use gpui::{Corners, Edges, relative};
use mcsapi_nearest::Nearest;

/// The position of a [`ToggleButton`] within a group of buttons: the edges of the
/// group that the button touches.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ToggleButtonPosition(Edges<bool>);

impl ToggleButtonPosition {
    pub const HORIZONTAL_FIRST: Self = Self::in_row(true, false);
    pub const HORIZONTAL_MIDDLE: Self = Self::in_row(false, false);
    pub const HORIZONTAL_LAST: Self = Self::in_row(false, true);

    /// A place in a group that has only one row.
    const fn in_row(left: bool, right: bool) -> Self {
        Self(Edges {
            top: true,
            right,
            bottom: true,
            left,
        })
    }

    pub(crate) fn to_rounding(self) -> ButtonLikeRounding {
        let touched = self.0;
        ButtonLikeRounding(Corners {
            top_left: touched.top && touched.left,
            top_right: touched.top && touched.right,
            bottom_right: touched.bottom && touched.right,
            bottom_left: touched.bottom && touched.left,
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToggleButtonGroupStyle {
    Transparent,
    Filled,
    Outlined,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToggleButtonGroupSize {
    Default,
    Medium,
    Large,
    Custom(Rems),
}

#[derive(IntoElement)]
pub struct ToggleButtonGroup<T, const COLS: usize = 3, const ROWS: usize = 1>
where
    T: ButtonBuilder,
{
    group_name: SharedString,
    rows: [[T; COLS]; ROWS],
    style: ToggleButtonGroupStyle,
    size: ToggleButtonGroupSize,
    label_size: LabelSize,
    group_width: Option<DefiniteLength>,
    auto_width: bool,
    selected_index: usize,
    tab_index: Option<isize>,
}

impl<T: ButtonBuilder, const COLS: usize> ToggleButtonGroup<T, COLS> {
    pub fn single_row(group_name: impl Into<SharedString>, buttons: [T; COLS]) -> Self {
        Self {
            group_name: group_name.into(),
            rows: [buttons],
            style: ToggleButtonGroupStyle::Transparent,
            size: ToggleButtonGroupSize::Default,
            label_size: LabelSize::Small,
            group_width: None,
            auto_width: false,
            selected_index: 0,
            tab_index: None,
        }
    }
}

impl<T: ButtonBuilder, const COLS: usize> ToggleButtonGroup<T, COLS, 2> {
    pub fn two_rows(
        group_name: impl Into<SharedString>,
        first_row: [T; COLS],
        second_row: [T; COLS],
    ) -> Self {
        Self {
            group_name: group_name.into(),
            rows: [first_row, second_row],
            style: ToggleButtonGroupStyle::Transparent,
            size: ToggleButtonGroupSize::Default,
            label_size: LabelSize::Small,
            group_width: None,
            auto_width: false,
            selected_index: 0,
            tab_index: None,
        }
    }
}

impl<T: ButtonBuilder, const COLS: usize, const ROWS: usize> ToggleButtonGroup<T, COLS, ROWS> {
    #[must_use]
    pub fn style(mut self, style: ToggleButtonGroupStyle) -> Self {
        self.style = style;
        self
    }

    #[must_use]
    pub fn size(mut self, size: ToggleButtonGroupSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected_index = index;
        self
    }

    /// Makes the button group size itself to fit the content of the buttons,
    /// rather than filling the full width of its parent.
    #[must_use]
    pub fn auto_width(mut self) -> Self {
        self.auto_width = true;
        self
    }

    #[must_use]
    pub fn label_size(mut self, label_size: LabelSize) -> Self {
        self.label_size = label_size;
        self
    }

    /// Sets the tab index for the toggle button group.
    /// The tab index is set to the initial value provided, then the
    /// value is incremented by the number of buttons in the group.
    #[must_use]
    pub fn tab_index(mut self, tab_index: &mut isize) -> Self {
        self.tab_index = Some(*tab_index);
        let buttons: isize = (COLS * ROWS).nearest();
        *tab_index += buttons;
        self
    }

    fn button_width() -> DefiniteLength {
        let columns: f32 = COLS.nearest();
        relative(1. / columns)
    }
}

impl<T: ButtonBuilder, const COLS: usize, const ROWS: usize> FixedWidth
    for ToggleButtonGroup<T, COLS, ROWS>
{
    fn width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.group_width = Some(width.into());
        self
    }

    fn full_width(mut self) -> Self {
        self.group_width = Some(relative(1.));
        self
    }
}
