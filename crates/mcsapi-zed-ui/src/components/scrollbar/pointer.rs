//! How a scrollbar follows the pointer: hovering, dragging and clicks.

use std::fmt::Debug;

use gpui::{Axis as ScrollbarAxis, Context, Pixels, Point, Window};

use super::{ScrollableHandle, layout::ScrollbarLayout, state::ScrollbarState};

pub(super) enum ParentHoverEvent {
    Within,
    Entered,
    Exited,
    Outside,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) enum ThumbState {
    #[default]
    Inactive,
    Hover(ScrollbarAxis),
    Dragging(ScrollbarAxis, Pixels),
}

impl ThumbState {
    pub(super) fn is_dragging(&self) -> bool {
        matches!(*self, ThumbState::Dragging(..))
    }
}

impl<T: ScrollableHandle> ScrollbarState<T> {
    pub(super) fn is_dragging(&self) -> bool {
        self.thumb_state.is_dragging()
    }

    pub(super) fn set_dragging(
        &mut self,
        axis: ScrollbarAxis,
        drag_offset: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_thumb_state(ThumbState::Dragging(axis, drag_offset), window, cx);
        self.scroll_handle().drag_started();
    }

    pub(super) fn update_hovered_thumb(
        &mut self,
        position: &Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_thumb_state(
            if let Some(&ScrollbarLayout { axis, .. }) =
                self.last_prepaint_state.as_ref().and_then(|state| {
                    state
                        .thumb_for_position(position)
                        .filter(|thumb| thumb.cursor_hitbox.is_hovered(window))
                })
            {
                ThumbState::Hover(axis)
            } else {
                ThumbState::Inactive
            },
            window,
            cx,
        );
    }

    pub(super) fn set_thumb_state(
        &mut self,
        state: ThumbState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.thumb_state != state {
            if state == ThumbState::Inactive {
                self.schedule_auto_hide(window, cx);
            } else {
                self.set_visibility(self.show_state.toggle_visible(self.show_behavior), cx);
                self._auto_hide_task.take();
            }
            self.thumb_state = state;
            cx.notify();
        }
    }

    pub(super) fn update_parent_hovered(&mut self, window: &Window) -> ParentHoverEvent {
        let last_parent_hovered = self.mouse_in_parent;
        self.mouse_in_parent = self.parent_hovered(window);
        let state_changed = self.mouse_in_parent != last_parent_hovered;
        match (self.mouse_in_parent, state_changed) {
            (true, true) => ParentHoverEvent::Entered,
            (true, false) => ParentHoverEvent::Within,
            (false, true) => ParentHoverEvent::Exited,
            (false, false) => ParentHoverEvent::Outside,
        }
    }

    pub(super) fn parent_hovered(&self, window: &Window) -> bool {
        self.last_prepaint_state
            .as_ref()
            .is_some_and(|state| state.parent_bounds_hitbox.is_hovered(window))
    }

    pub(super) fn hit_for_position(&self, position: &Point<Pixels>) -> Option<&ScrollbarLayout> {
        self.last_prepaint_state
            .as_ref()
            .and_then(|state| state.hit_for_position(position))
    }
}
