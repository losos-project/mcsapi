//! The mouse events of a scrollbar: clicks, drags, hovering and the wheel.

use gpui::{
    Along, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ScrollWheelEvent, Window,
};

use super::{
    ScrollableHandle, ScrollbarElement,
    layout::{ScrollbarLayout, ScrollbarMouseEvent},
    pointer::{ParentHoverEvent, ThumbState},
};

impl<T: ScrollableHandle> ScrollbarElement<T> {
    /// Starts a drag on the thumb, or jumps to a click on the track.
    pub(super) fn listen_for_mouse_down(&self, capture_phase: DispatchPhase, window: &mut Window) {
        window.on_mouse_event({
            let state = self.state.clone();

            move |event: &MouseDownEvent, phase, window, cx| {
                state.update(cx, |state, cx| {
                    let Some(scrollbar_layout) = (phase == capture_phase
                        && event.button == MouseButton::Left)
                        .then(|| state.hit_for_position(&event.position))
                        .flatten()
                    else {
                        return;
                    };

                    let ScrollbarLayout {
                        thumb_bounds, axis, ..
                    } = scrollbar_layout;

                    if thumb_bounds.contains(&event.position) {
                        let offset = event.position.along(*axis) - thumb_bounds.origin.along(*axis);
                        state.set_dragging(*axis, offset, window, cx);
                    } else {
                        let scroll_handle = state.scroll_handle();
                        let click_offset = scrollbar_layout.compute_click_offset(
                            event.position,
                            scroll_handle.max_offset(),
                            ScrollbarMouseEvent::TrackClick,
                        );
                        state.set_offset(
                            scroll_handle.offset().apply_along(*axis, |_| click_offset),
                            cx,
                        );
                    };

                    cx.stop_propagation();
                });
            }
        });
    }

    /// Keeps the hovered thumb right while the content scrolls under the pointer.
    pub(super) fn listen_for_scroll_wheel(&self, window: &mut Window) {
        window.on_mouse_event({
            let state = self.state.clone();

            move |event: &ScrollWheelEvent, phase, window, cx| {
                state.update(cx, |state, cx| {
                    if phase.capture() && state.parent_hovered(window) {
                        state.update_hovered_thumb(&event.position, window, cx)
                    }
                });
            }
        });
    }

    /// Follows a drag, and otherwise shows the scrollbar while its parent is hovered.
    pub(super) fn listen_for_mouse_move(&self, capture_phase: DispatchPhase, window: &mut Window) {
        window.on_mouse_event({
            let state = self.state.clone();

            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != capture_phase {
                    return;
                }

                match state.read(cx).thumb_state {
                    ThumbState::Dragging(axis, drag_state) if event.dragging() => {
                        if let Some(scrollbar_layout) = state.read(cx).thumb_for_axis(axis) {
                            let scroll_handle = state.read(cx).scroll_handle();
                            let drag_offset = scrollbar_layout.compute_click_offset(
                                event.position,
                                scroll_handle.max_offset(),
                                ScrollbarMouseEvent::ThumbDrag(drag_state),
                            );
                            let new_offset =
                                scroll_handle.offset().apply_along(axis, |_| drag_offset);

                            state.update(cx, |state, cx| state.set_offset(new_offset, cx));
                            cx.stop_propagation();
                        }
                    }
                    _ => state.update(cx, |state, cx| match state.update_parent_hovered(window) {
                        hover @ ParentHoverEvent::Entered | hover @ ParentHoverEvent::Within
                            if event.pressed_button.is_none() =>
                        {
                            if matches!(hover, ParentHoverEvent::Entered) {
                                state.show_scrollbars(window, cx);
                            }
                            state.update_hovered_thumb(&event.position, window, cx);
                            if state.thumb_state != ThumbState::Inactive {
                                cx.stop_propagation();
                            }
                        }
                        ParentHoverEvent::Exited => {
                            state.set_thumb_state(ThumbState::Inactive, window, cx);
                        }
                        _ => {}
                    }),
                }
            }
        });
    }

    /// Ends a drag.
    pub(super) fn listen_for_mouse_up(&self, capture_phase: DispatchPhase, window: &mut Window) {
        window.on_mouse_event({
            let state = self.state.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != capture_phase {
                    return;
                }

                state.update(cx, |state, cx| {
                    if state.is_dragging() {
                        state.scroll_handle().drag_ended();
                    }

                    if !state.parent_hovered(window) {
                        state.schedule_auto_hide(window, cx);
                        return;
                    }

                    state.update_hovered_thumb(&event.position, window, cx);
                });
            }
        });
    }
}
