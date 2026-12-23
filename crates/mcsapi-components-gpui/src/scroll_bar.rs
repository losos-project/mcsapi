//! [`ScrollBar`], what shows where a scrolled thing is and drags it.

use gpui::{App, ElementId, IntoElement, RenderOnce, Styled, Window, div, px};
use ui::{ScrollAxes, ScrollableHandle, Scrollbars, WithScrollbar as _};

/// The ways something scrolls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Way {
    Down,
    Across,
    Both,
}

/// A bar over the nearest `relative()` parent, for as long as something in
/// it does not fit. A [`ScrollArea`](crate::ScrollArea) has its own: this
/// is for what scrolls itself through `handle`, such as a uniform list.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct ScrollBar<T: ScrollableHandle> {
    id: ElementId,
    handle: T,
    way: Way,
    outside: f32,
}

impl<T: ScrollableHandle> ScrollBar<T> {
    /// A bar down the right edge that shows and moves `handle`. `id` must
    /// be unique in the window, and keep its handle.
    pub fn new(id: impl Into<ElementId>, handle: &T) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            way: Way::Down,
            outside: 0.0,
        }
    }

    /// Draws the bar `distance` pixels outside the parent.
    pub fn outside(mut self, distance: f32) -> Self {
        self.outside = distance;
        self
    }

    pub(crate) fn along(mut self, way: Way) -> Self {
        self.way = way;
        self
    }
}

impl<T: ScrollableHandle> RenderOnce for ScrollBar<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::tokens::ensure_installed(cx);
        let (axes, right, bottom) = match self.way {
            Way::Down => (ScrollAxes::Vertical, self.outside, 0.0),
            Way::Across => (ScrollAxes::Horizontal, 0.0, self.outside),
            Way::Both => (ScrollAxes::Both, self.outside, self.outside),
        };
        let bars = Scrollbars::always_visible(axes)
            .id(ElementId::from((self.id, "scrollbar")))
            .tracked_scroll_handle(&self.handle);
        div()
            .absolute()
            .top_0()
            .left_0()
            .right(px(-right))
            .bottom(px(-bottom))
            .custom_scrollbars(bars, window, cx)
    }
}
