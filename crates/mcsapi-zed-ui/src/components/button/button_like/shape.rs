//! The size and corners of a button, and where its icon and key binding go.

use crate::prelude::*;
use gpui::{Corners, Rems};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy, Default)]
pub enum IconPosition {
    #[default]
    Start,
    End,
}

#[derive(Default, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum KeybindingPosition {
    Start,
    #[default]
    End,
}

/// The corners that are round on a button that may have straight edges.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) struct ButtonLikeRounding(pub(crate) Corners<bool>);

impl ButtonLikeRounding {
    pub const ALL: Self = Self::sides(true, true);
    pub const LEFT: Self = Self::sides(true, false);
    pub const RIGHT: Self = Self::sides(false, true);

    const fn sides(left: bool, right: bool) -> Self {
        Self(Corners {
            top_left: left,
            top_right: right,
            bottom_right: right,
            bottom_left: left,
        })
    }
}

/// The height of a button.
///
/// Can also be used to size non-button elements to align with [`Button`]s.
#[derive(Default, PartialEq, Clone, Copy)]
pub enum ButtonSize {
    Large,
    Medium,
    #[default]
    Default,
    Compact,
    None,
}

impl ButtonSize {
    #[must_use]
    pub fn rems(self) -> Rems {
        match self {
            ButtonSize::Large => rems_from_px(32_f32),
            ButtonSize::Medium => rems_from_px(28_f32),
            ButtonSize::Default => rems_from_px(22_f32),
            ButtonSize::Compact => rems_from_px(18_f32),
            ButtonSize::None => rems_from_px(16_f32),
        }
    }
}
