//! Lays out the thumbs and moves the fade on before a scrollbar is painted.

use gpui::{
    Along, Anchor, App, Axis as ScrollbarAxis, Bounds, Edges, GlobalElementId, HitboxBehavior,
    Pixels, Window, ease_in_out,
};
use smallvec::SmallVec;
use web_time::Instant;

use super::{
    BORDER_WIDTH, SCROLLBAR_PADDING, ScrollableHandle, ScrollbarElement, ScrollbarStyle,
    layout::ScrollbarLayout,
    visibility::{AnimationState, DELTA_MAX},
};

impl<T: ScrollableHandle> ScrollbarElement<T> {
    /// Places the thumb and the track of each axis that can scroll.
    pub(super) fn layout_thumbs(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) -> SmallVec<[ScrollbarLayout; 2]> {
        let state = self.state.read(cx);
        let thumb_ranges = state.thumb_ranges().collect::<SmallVec<[_; 2]>>();
        let width = state.style.to_pixels();
        let track_color = state.track_color.as_ref();

        let additional_padding = if thumb_ranges.len() == 2 {
            width
        } else {
            Pixels::ZERO
        };

        thumb_ranges
            .into_iter()
            .map(|(axis, thumb_range, reserved_space)| {
                let track_anchor = match axis {
                    ScrollbarAxis::Horizontal => Anchor::BottomLeft,
                    ScrollbarAxis::Vertical => Anchor::TopRight,
                };

                let scroll_track_bounds = Bounds::from_anchor_and_size(
                    track_anchor,
                    self.origin + bounds.corner(track_anchor),
                    bounds.size.apply_along(axis.invert(), |_| {
                        width
                            + match state.style {
                                ScrollbarStyle::Regular => 2 * SCROLLBAR_PADDING,
                                ScrollbarStyle::Editor => Pixels::ZERO,
                            }
                    }),
                );

                let has_border = track_color.is_some_and(|track_colors| track_colors.has_border);

                // Rounded style needs a bit of padding, whereas for editor scrollbars,
                // we want the full length of the track
                let thumb_container_bounds = match state.style {
                    ScrollbarStyle::Regular => scroll_track_bounds.dilate(-SCROLLBAR_PADDING),
                    ScrollbarStyle::Editor if has_border => {
                        scroll_track_bounds.extend(match axis {
                            ScrollbarAxis::Horizontal => Edges {
                                top: -BORDER_WIDTH,
                                ..Default::default()
                            },

                            ScrollbarAxis::Vertical => Edges {
                                left: -BORDER_WIDTH,
                                ..Default::default()
                            },
                        })
                    }
                    ScrollbarStyle::Editor => scroll_track_bounds,
                };

                let available_space = thumb_container_bounds.size.along(axis) - additional_padding;

                let thumb_offset = thumb_range.start * available_space;
                let thumb_end = thumb_range.end * available_space;
                let thumb_bounds = Bounds::new(
                    thumb_container_bounds
                        .origin
                        .apply_along(axis, |origin| origin + thumb_offset),
                    thumb_container_bounds
                        .size
                        .apply_along(axis, |_| thumb_end - thumb_offset),
                );

                let needs_scroll_track = reserved_space.needs_scroll_track();

                ScrollbarLayout {
                    thumb_bounds,
                    track_bounds: thumb_container_bounds,
                    axis,
                    cursor_hitbox: window.insert_hitbox(
                        if needs_scroll_track {
                            if has_border && state.style == ScrollbarStyle::Editor {
                                scroll_track_bounds
                            } else {
                                thumb_container_bounds
                            }
                        } else {
                            thumb_bounds
                        },
                        HitboxBehavior::BlockMouseExceptScroll,
                    ),
                    track_config: track_color
                        .filter(|_| needs_scroll_track)
                        .map(|color| (scroll_track_bounds, color.clone())),
                    reserved_space,
                }
            })
            .collect()
    }

    /// Moves a running fade one frame on, and returns how far the thumb has faded.
    pub(super) fn advance_autohide(
        &self,
        id: Option<&GlobalElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<f32> {
        self.state
            .read(cx)
            .show_state
            .animation_state()
            .map(|state| match state {
                AnimationState::InProgress {
                    current_delta,
                    animation_duration: delta_duration,
                    showing: should_invert,
                } => {
                    if cx.reduce_motion() {
                        self.state.update(cx, |state, _| {
                            let has_border = state
                                .track_color
                                .as_ref()
                                .is_some_and(|track_colors| track_colors.has_border);
                            state.show_state.set_delta(DELTA_MAX, has_border)
                        });
                        if should_invert { 0.0 } else { DELTA_MAX }
                    } else {
                        window.with_element_state(id.unwrap(), |state, window| {
                            let state = state.unwrap_or_else(|| Instant::now());
                            let current = Instant::now();

                            let new_delta = DELTA_MAX.min(
                                current_delta + (current - state).div_duration_f32(delta_duration),
                            );
                            self.state.update(cx, |state, _| {
                                let has_border = state
                                    .track_color
                                    .as_ref()
                                    .is_some_and(|track_colors| track_colors.has_border);
                                state.show_state.set_delta(new_delta, has_border)
                            });

                            window.request_animation_frame();
                            let delta = if should_invert {
                                DELTA_MAX - current_delta
                            } else {
                                current_delta
                            };
                            (ease_in_out(delta), current)
                        })
                    }
                }
                AnimationState::Stale => 1.0,
            })
    }
}
