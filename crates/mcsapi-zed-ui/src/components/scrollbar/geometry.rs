//! Where the thumbs of a scrollbar are, and the space they need.

use std::ops::{Not, Range};

use gpui::{Along, Axis as ScrollbarAxis, IsZero, Pixels, px};

use super::{
    SCROLLBAR_PADDING, ScrollAxes, ScrollableHandle, layout::ScrollbarLayout,
    options::ReservedSpace, state::ScrollbarState,
};

impl<T: ScrollableHandle> ScrollbarState<T> {
    #[inline]
    pub(super) fn visible_axes(&self) -> Option<ScrollAxes> {
        match (&self.visibility.x, &self.visibility.y) {
            (ReservedSpace::None, ReservedSpace::None) => None,
            (ReservedSpace::None, _) => Some(ScrollAxes::Vertical),
            (_, ReservedSpace::None) => Some(ScrollAxes::Horizontal),
            _ => Some(ScrollAxes::Both),
        }
    }

    pub(super) fn space_to_reserve_for(&self, axis: ScrollbarAxis) -> Option<Pixels> {
        (self.show_state.is_disabled().not()
            && self
                .visibility
                .along(axis)
                .needs_space_reserved(self.scroll_handle().max_offset().along(axis)))
        .then(|| self.space_to_reserve())
    }

    fn space_to_reserve(&self) -> Pixels {
        self.style.to_pixels() + 2 * SCROLLBAR_PADDING
    }

    pub(super) fn thumb_for_axis(&self, axis: ScrollbarAxis) -> Option<&ScrollbarLayout> {
        self.last_prepaint_state
            .as_ref()
            .and_then(|state| state.thumbs.iter().find(|thumb| thumb.axis == axis))
    }

    pub(super) fn thumb_ranges(
        &self,
    ) -> impl Iterator<Item = (ScrollbarAxis, Range<f32>, ReservedSpace)> + '_ {
        const MINIMUM_THUMB_SIZE: Pixels = px(25.);
        let max_offset = self.scroll_handle().max_offset();
        let viewport_size = self.scroll_handle().viewport().size;
        let current_offset = self.scroll_handle().offset();

        [ScrollbarAxis::Horizontal, ScrollbarAxis::Vertical]
            .into_iter()
            .filter(|&axis| self.visibility.along(axis).is_visible())
            .filter_map(move |axis| {
                let max_offset = max_offset.along(axis);
                let viewport_size = viewport_size.along(axis);
                if max_offset.is_zero() || viewport_size.is_zero() {
                    return None;
                }
                let content_size = viewport_size + max_offset;
                let visible_percentage = viewport_size / content_size;
                let thumb_size = MINIMUM_THUMB_SIZE.max(viewport_size * visible_percentage);
                if thumb_size > viewport_size {
                    return None;
                }
                let current_offset = current_offset
                    .along(axis)
                    .clamp(-max_offset, Pixels::ZERO)
                    .abs();
                let start_offset = (current_offset / max_offset) * (viewport_size - thumb_size);
                let thumb_percentage_start = start_offset / viewport_size;
                let thumb_percentage_end = (start_offset + thumb_size) / viewport_size;
                Some((
                    axis,
                    thumb_percentage_start..thumb_percentage_end,
                    self.visibility.along(axis),
                ))
            })
    }
}
