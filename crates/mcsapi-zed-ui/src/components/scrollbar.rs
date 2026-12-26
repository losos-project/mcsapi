mod auto_hide;
mod element;
mod geometry;
mod layout;
mod mouse;
mod options;
mod paint;
mod pointer;
mod prepaint;
mod scrollable_handle;
pub mod scrollbars;
mod state;
#[cfg(test)]
mod tests;
mod uniform_list;
mod visibility;
mod with_scrollbar;

use gpui::{App, ElementId, EntityId, Hsla, Pixels, Point, ScrollHandle, px};

use crate::scrollbars::{ScrollbarVisibility, ShowScrollbar};

pub use element::ScrollbarElement;
pub use layout::ScrollbarPrepaintState;
use options::ReservedSpace;
pub use options::{ScrollAxes, ScrollbarRevealPolicy, ScrollbarStyle};
pub use scrollable_handle::ScrollableHandle;
pub use state::on_new_scrollbars;
pub use with_scrollbar::WithScrollbar;

pub const EDITOR_SCROLLBAR_WIDTH: Pixels = ScrollbarStyle::Editor.to_pixels();
const SCROLLBAR_PADDING: Pixels = px(4.);
const BORDER_WIDTH: Pixels = px(1.);

#[derive(Clone)]
enum Handle<T: ScrollableHandle> {
    Tracked(T),
    Untracked(fn() -> T),
}

/// The view that is drawn again whenever the scrollbar scrolls.
#[derive(Clone, Copy)]
enum NotifiedView {
    Nobody,
    /// The view that contains the scrollbar.
    Parent,
    Entity(EntityId),
}

#[derive(Clone)]
pub struct Scrollbars<T: ScrollableHandle = ScrollHandle> {
    id: Option<ElementId>,
    get_visibility: fn(&App) -> ShowScrollbar,
    notified_view: NotifiedView,
    scrollable_handle: Handle<T>,
    visibility: Point<ReservedSpace>,
    style: Option<ScrollbarStyle>,
    reveal_policy: ScrollbarRevealPolicy,
    track_color: Option<Hsla>,
    border: bool,
}

impl Scrollbars {
    #[must_use]
    pub fn new(show_along: ScrollAxes) -> Self {
        Self::new_with_setting(show_along, |_| ShowScrollbar::default())
    }

    #[must_use]
    pub fn always_visible(show_along: ScrollAxes) -> Self {
        Self::new_with_setting(show_along, |_| ShowScrollbar::Always)
    }

    #[must_use]
    pub fn for_settings<S: ScrollbarVisibility + Default>() -> Scrollbars {
        Scrollbars::new_with_setting(ScrollAxes::Both, |cx| S::default().visibility(cx))
    }
}

impl Scrollbars {
    fn new_with_setting(show_along: ScrollAxes, get_visibility: fn(&App) -> ShowScrollbar) -> Self {
        Self {
            id: None,
            get_visibility,
            scrollable_handle: Handle::Untracked(ScrollHandle::new),
            notified_view: NotifiedView::Nobody,
            visibility: show_along.apply_to(Point::default(), ReservedSpace::Thumb),
            style: None,
            reveal_policy: ScrollbarRevealPolicy::default(),
            track_color: None,
            border: false,
        }
    }
}

impl<ScrollHandle: ScrollableHandle> Scrollbars<ScrollHandle> {
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    fn ensure_id(mut self, id: impl Into<ElementId>) -> Self {
        if self.id.is_none() {
            self.id = Some(id.into());
        }
        self
    }

    /// Notify the current context whenever this scrollbar gets a scroll event
    #[must_use]
    pub fn notify_content(mut self) -> Self {
        self.notified_view = NotifiedView::Parent;
        self
    }

    /// Set a parent model which should be notified whenever this scrollbar gets a scroll event.
    #[must_use]
    pub fn tracked_entity(mut self, entity_id: EntityId) -> Self {
        self.notified_view = NotifiedView::Entity(entity_id);
        self
    }

    pub fn tracked_scroll_handle<TrackedHandle: ScrollableHandle>(
        self,
        tracked_scroll_handle: &TrackedHandle,
    ) -> Scrollbars<TrackedHandle> {
        let Self {
            id,
            notified_view,
            visibility,
            get_visibility,
            track_color,
            border,
            style,
            reveal_policy,
            ..
        } = self;

        Scrollbars {
            scrollable_handle: Handle::Tracked(tracked_scroll_handle.clone()),
            id,
            notified_view,
            visibility,
            track_color,
            border,
            get_visibility,
            style,
            reveal_policy,
        }
    }

    #[must_use]
    pub fn show_along(mut self, along: ScrollAxes) -> Self {
        self.visibility = along.apply_to(self.visibility, ReservedSpace::Thumb);
        self
    }

    #[must_use]
    pub fn style(mut self, style: ScrollbarStyle) -> Self {
        self.style = Some(style);
        self
    }

    #[must_use]
    pub fn reveal_policy(mut self, reveal_policy: ScrollbarRevealPolicy) -> Self {
        self.reveal_policy = reveal_policy;
        self
    }

    #[must_use]
    pub fn with_track_along(mut self, along: ScrollAxes, background_color: Hsla) -> Self {
        self.visibility = along.apply_to(self.visibility, ReservedSpace::Track);
        self.track_color = Some(background_color);
        self
    }

    #[must_use]
    pub fn with_stable_track_along(mut self, along: ScrollAxes, background_color: Hsla) -> Self {
        self.visibility = along.apply_to(self.visibility, ReservedSpace::StableTrack);
        self.track_color = Some(background_color);
        self.border = true;
        self
    }
}
