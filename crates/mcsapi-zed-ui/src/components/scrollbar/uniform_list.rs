//! Scrollbars as the decoration of a uniform list.

use std::ops::Range;

use gpui::{App, Bounds, IntoElement, Pixels, Point, UniformListDecoration, Window};

use super::{ScrollableHandle, ScrollbarElement, state::ScrollbarStateWrapper};

impl<T: ScrollableHandle> UniformListDecoration for ScrollbarStateWrapper<T> {
    fn compute(
        &self,
        _visible_range: Range<usize>,
        _bounds: Bounds<Pixels>,
        scroll_offset: Point<Pixels>,
        _item_height: Pixels,
        _item_count: usize,
        _window: &mut Window,
        _cx: &mut App,
    ) -> gpui::AnyElement {
        ScrollbarElement {
            origin: -scroll_offset,
            state: self.0.clone(),
        }
        .into_any_element()
    }
}

// impl WithScrollbar for UniformList {
//     type Output = Self;

//     #[track_caller]
//     fn custom_scrollbars<S, T>(
//         self,
//         config: Scrollbars<S, T>,
//         window: &mut Window,
//         cx: &mut App,
//     ) -> Self::Output
//     where
//         S: ScrollbarVisibilitySetting,
//         T: ScrollableHandle,
//     {
//         let scrollbar = get_scrollbar_state(config, std::panic::Location::caller(), window, cx);
//         self.when_some(
//             scrollbar.read_with(cx, |wrapper, cx| {
//                 wrapper
//                     .0
//                     .read(cx)
//                     .handle_to_track::<UniformListScrollHandle>()
//                     .cloned()
//             }),
//             |this, handle| this.track_scroll(handle),
//         )
//         .with_decoration(scrollbar)
//     }
// }
