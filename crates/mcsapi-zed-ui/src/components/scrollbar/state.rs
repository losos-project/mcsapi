//! The state of a scrollbar, which is kept across frames.

use std::any::Any;

use gpui::{
    App, Context, Entity, EntityId, Hsla, IntoElement, Pixels, Point, Render, ScrollHandle, Task,
    Window,
};

use super::{
    Handle, NotifiedView, ScrollableHandle, ScrollbarElement, ScrollbarPrepaintState,
    ScrollbarRevealPolicy, ScrollbarStyle, Scrollbars,
    options::ReservedSpace,
    pointer::ThumbState,
    visibility::{ShowBehavior, VisibilityState},
};
use crate::scrollbars::ShowScrollbar;

#[derive(Clone)]
pub(super) struct TrackColors {
    pub(super) background: Hsla,
    pub(super) has_border: bool,
}

pub fn on_new_scrollbars<T: gpui::Global>(cx: &mut App) {
    cx.observe_new::<ScrollbarState>(|_, window, cx| {
        if let Some(window) = window {
            cx.observe_global_in::<T>(window, ScrollbarState::settings_changed)
                .detach();
        }
    })
    .detach();
}

/// This is used to ensure notifies within the state do not notify the parent
/// unintentionally.
pub(super) struct ScrollbarStateWrapper<T: ScrollableHandle>(pub(super) Entity<ScrollbarState<T>>);

/// A scrollbar state that should be persisted across frames.
pub(super) struct ScrollbarState<T: ScrollableHandle = ScrollHandle> {
    pub(super) thumb_state: ThumbState,
    notify_id: Option<EntityId>,
    manually_added: bool,
    scroll_handle: T,
    pub(super) show_behavior: ShowBehavior,
    pub(super) get_visibility: fn(&App) -> ShowScrollbar,
    pub(super) visibility: Point<ReservedSpace>,
    pub(super) track_color: Option<TrackColors>,
    pub(super) reveal_policy: ScrollbarRevealPolicy,
    pub(super) show_state: VisibilityState,
    pub(super) style: ScrollbarStyle,
    pub(super) mouse_in_parent: bool,
    pub(super) last_prepaint_state: Option<ScrollbarPrepaintState>,
    pub(super) auto_hide_task: Option<Task<()>>,
}

impl<T: ScrollableHandle> ScrollbarState<T> {
    pub(super) fn new_from_config(
        config: Scrollbars<T>,
        parent_id: EntityId,
        cx: &mut Context<Self>,
    ) -> Self {
        let (manually_added, scroll_handle) = match config.scrollable_handle {
            Handle::Tracked(handle) => (true, handle),
            Handle::Untracked(func) => (false, func()),
        };

        let show_behavior = ShowBehavior::from_setting((config.get_visibility)(cx), cx);
        ScrollbarState {
            thumb_state: ThumbState::default(),
            notify_id: match config.notified_view {
                NotifiedView::Nobody => None,
                NotifiedView::Parent => Some(parent_id),
                NotifiedView::Entity(entity_id) => Some(entity_id),
            },
            manually_added,
            scroll_handle,
            visibility: config.visibility,
            track_color: config.track_color.map(|color| TrackColors {
                background: color,
                has_border: config.border,
            }),
            show_behavior,
            get_visibility: config.get_visibility,
            style: config.style.unwrap_or_default(),
            reveal_policy: config.reveal_policy,
            show_state: VisibilityState::from_behavior(show_behavior),
            mouse_in_parent: true,
            last_prepaint_state: None,
            auto_hide_task: None,
        }
    }

    pub(super) fn handle_to_track<Handle: ScrollableHandle>(&self) -> Option<&Handle> {
        (!self.manually_added)
            .then(|| (self.scroll_handle() as &dyn Any).downcast_ref::<Handle>())
            .flatten()
    }

    pub(super) fn scroll_handle(&self) -> &T {
        &self.scroll_handle
    }

    pub(super) fn set_offset(&mut self, offset: Point<Pixels>, cx: &mut Context<Self>) {
        self.scroll_handle.set_offset(offset);
        self.notify_parent(cx);
        cx.notify();
    }

    pub(super) fn update_colors(&mut self, track_color: Option<Hsla>, has_border: bool) {
        self.track_color = track_color.map(|color| TrackColors {
            background: color,
            has_border,
        });
    }

    pub(super) fn visible(&self) -> bool {
        self.show_state.is_visible()
    }

    #[inline]
    pub(super) fn disabled(&self) -> bool {
        self.show_state.is_disabled()
    }

    fn notify_parent(&self, cx: &mut App) {
        if let Some(entity_id) = self.notify_id {
            cx.notify(entity_id);
        }
    }
}

impl<T: ScrollableHandle> Render for ScrollbarState<T> {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ScrollbarElement {
            state: cx.entity(),
            origin: Point::default(),
        }
    }
}
