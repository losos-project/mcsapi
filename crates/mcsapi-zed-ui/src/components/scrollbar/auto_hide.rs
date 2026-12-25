//! Shows a scrollbar, and hides it again after a while.

use std::time::Duration;

use gpui::{Context, Window};
use gpui_util::ResultExt;

use super::{
    ScrollableHandle,
    pointer::ThumbState,
    state::ScrollbarState,
    visibility::{ShowBehavior, VisibilityState},
};

const SCROLLBAR_HIDE_DELAY_INTERVAL: Duration = Duration::from_secs(1);

impl<T: ScrollableHandle> ScrollbarState<T> {
    pub(super) fn settings_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_show_behavior(
            ShowBehavior::from_setting((self.get_visibility)(cx), cx),
            window,
            cx,
        );
    }

    /// Schedules a scrollbar auto hide if no auto hide is currently in progress yet.
    pub(super) fn schedule_auto_hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self._auto_hide_task.is_none() {
            self._auto_hide_task = (self.visible() && self.show_behavior == ShowBehavior::Autohide)
                .then(|| {
                    cx.spawn_in(window, async move |scrollbar_state, cx| {
                        cx.background_executor()
                            .timer(SCROLLBAR_HIDE_DELAY_INTERVAL)
                            .await;
                        scrollbar_state
                            .update(cx, |state, cx| {
                                if state.thumb_state == ThumbState::Inactive {
                                    state.set_visibility(VisibilityState::for_autohide(), cx);
                                }
                                state._auto_hide_task.take();
                            })
                            .log_err();
                    })
                });
        }
    }

    pub(super) fn show_scrollbars(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let visibility = self.show_state.toggle_visible(self.show_behavior);
        self.set_visibility(visibility, cx);
        self._auto_hide_task.take();
        self.schedule_auto_hide(window, cx);
    }

    fn set_show_behavior(
        &mut self,
        behavior: ShowBehavior,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.show_behavior != behavior {
            self.show_behavior = behavior;
            self.set_visibility(VisibilityState::from_behavior(behavior), cx);
            self.schedule_auto_hide(window, cx);
            cx.notify();
        }
    }

    pub(super) fn set_visibility(&mut self, visibility: VisibilityState, cx: &mut Context<Self>) {
        if self.show_state != visibility {
            self.show_state = visibility;
            cx.notify();
        }
    }
}
