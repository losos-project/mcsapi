//! The positions of the thumbs and tracks in one frame.

use gpui::{Along, Axis as ScrollbarAxis, Bounds, Hitbox, Pixels, Point, px};
use smallvec::SmallVec;

use super::{ScrollbarRevealPolicy, options::ReservedSpace, state::TrackColors};

#[derive(Clone, Copy)]
pub(super) enum ScrollbarMouseEvent {
    TrackClick,
    ThumbDrag(Pixels),
}

pub(super) struct ScrollbarLayout {
    pub(super) thumb_bounds: Bounds<Pixels>,
    pub(super) track_bounds: Bounds<Pixels>,
    pub(super) cursor_hitbox: Hitbox,
    pub(super) reserved_space: ReservedSpace,
    pub(super) track_config: Option<(Bounds<Pixels>, TrackColors)>,
    pub(super) axis: ScrollbarAxis,
}

impl ScrollbarLayout {
    pub(super) fn compute_click_offset(
        &self,
        event_position: Point<Pixels>,
        max_offset: Point<Pixels>,
        event_type: ScrollbarMouseEvent,
    ) -> Pixels {
        let Self {
            track_bounds,
            thumb_bounds,
            axis,
            ..
        } = self;
        let axis = *axis;

        let viewport_size = track_bounds.size.along(axis);
        let thumb_size = thumb_bounds.size.along(axis);
        let thumb_offset = match event_type {
            ScrollbarMouseEvent::TrackClick => thumb_size / 2.,
            ScrollbarMouseEvent::ThumbDrag(thumb_offset) => thumb_offset,
        };

        let thumb_start =
            (event_position.along(axis) - track_bounds.origin.along(axis) - thumb_offset)
                .clamp(px(0.), viewport_size - thumb_size);

        let max_offset = max_offset.along(axis);
        let percentage = if viewport_size > thumb_size {
            thumb_start / (viewport_size - thumb_size)
        } else {
            0.
        };

        -max_offset * percentage
    }
}

impl PartialEq for ScrollbarLayout {
    fn eq(&self, other: &Self) -> bool {
        if self.axis != other.axis {
            return false;
        }

        let axis = self.axis;
        let thumb_offset =
            self.thumb_bounds.origin.along(axis) - self.track_bounds.origin.along(axis);
        let other_thumb_offset =
            other.thumb_bounds.origin.along(axis) - other.track_bounds.origin.along(axis);

        thumb_offset == other_thumb_offset
            && self.thumb_bounds.size.along(axis) == other.thumb_bounds.size.along(axis)
    }
}

pub struct ScrollbarPrepaintState {
    pub(super) parent_bounds_hitbox: Hitbox,
    pub(super) thumbs: SmallVec<[ScrollbarLayout; 2]>,
    pub(super) position: ScrollbarPosition,
}

impl ScrollbarPrepaintState {
    pub(super) fn thumb_for_position(&self, position: Point<Pixels>) -> Option<&ScrollbarLayout> {
        self.thumbs
            .iter()
            .find(|info| info.thumb_bounds.contains(&position))
    }

    pub(super) fn hit_for_position(&self, position: Point<Pixels>) -> Option<&ScrollbarLayout> {
        self.thumbs.iter().find(|info| {
            if info.reserved_space.needs_scroll_track() {
                info.track_bounds.contains(&position)
            } else {
                info.thumb_bounds.contains(&position)
            }
        })
    }

    pub(super) fn should_show_scrollbars(
        &self,
        previous: Option<&Self>,
        reveal_policy: ScrollbarRevealPolicy,
    ) -> bool {
        let Some(previous) = previous else {
            return true;
        };
        let scroll_position_changed = self.thumbs.iter().any(|thumb| {
            self.position
                .changed_independently_of_content(previous.position, thumb.axis)
        });

        reveal_policy.should_reveal(self != previous, scroll_position_changed)
    }
}

impl PartialEq for ScrollbarPrepaintState {
    fn eq(&self, other: &Self) -> bool {
        self.thumbs == other.thumbs
    }
}

#[derive(Clone, Copy)]
pub(super) struct ScrollbarPosition {
    pub(super) offset: Point<Pixels>,
    pub(super) max_offset: Point<Pixels>,
}

impl ScrollbarPosition {
    pub(super) fn changed_independently_of_content(
        self,
        previous: Self,
        axis: ScrollbarAxis,
    ) -> bool {
        let offset_delta = self.offset.along(axis) - previous.offset.along(axis);
        if offset_delta == Pixels::ZERO {
            return false;
        }

        let max_offset_delta = self.max_offset.along(axis) - previous.max_offset.along(axis);
        offset_delta != -max_offset_delta
    }
}
