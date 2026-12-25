//! The choices a caller makes about a scrollbar: its axes, style, track and when it appears.

use std::fmt::Debug;

use gpui::{Along, Axis as ScrollbarAxis, IsZero, Pixels, Point, px};

pub enum ScrollAxes {
    Horizontal,
    Vertical,
    Both,
}

impl ScrollAxes {
    pub(super) fn apply_to<T>(self, point: Point<T>, value: T) -> Point<T>
    where
        T: Debug + Default + PartialEq + Clone,
    {
        match self {
            Self::Horizontal => point.apply_along(ScrollbarAxis::Horizontal, |_| value),
            Self::Vertical => point.apply_along(ScrollbarAxis::Vertical, |_| value),
            Self::Both => Point::new(value.clone(), value),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum ReservedSpace {
    #[default]
    None,
    Thumb,
    Track,
    StableTrack,
}

impl ReservedSpace {
    pub(super) fn is_visible(&self) -> bool {
        *self != ReservedSpace::None
    }

    pub(super) fn needs_scroll_track(&self) -> bool {
        matches!(self, Self::Track | Self::StableTrack)
    }

    pub(super) fn needs_space_reserved(&self, max_offset: Pixels) -> bool {
        match self {
            Self::StableTrack => true,
            Self::Track => !max_offset.is_zero(),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ScrollbarStyle {
    #[default]
    Regular,
    Editor,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollbarRevealPolicy {
    #[default]
    ScrollOrContentChange,
    ScrollOnly,
}

impl ScrollbarRevealPolicy {
    pub(super) fn should_reveal(
        self,
        geometry_changed: bool,
        scroll_position_changed: bool,
    ) -> bool {
        match self {
            Self::ScrollOrContentChange => geometry_changed,
            Self::ScrollOnly => scroll_position_changed,
        }
    }
}

impl ScrollbarStyle {
    #[must_use]
    pub const fn to_pixels(&self) -> Pixels {
        match self {
            ScrollbarStyle::Regular => px(6.),
            ScrollbarStyle::Editor => px(15.),
        }
    }
}
