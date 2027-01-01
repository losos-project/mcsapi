//! shadcn's Pagination.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::*,
};

use crate::{Button, ButtonSize, ButtonVariant, Handler, Measure, words::t};

/// Page numbers to show for `current` of `total` pages, with `None` as an ellipsis.
///
/// Always shows the first and last page and one neighbor either side of `current`.
pub fn page_window(current: usize, total: usize) -> impl Iterator<Item = Option<usize>> {
    // Up to seven pages fit without an ellipsis, so they all show.
    let elided = total > 7;
    // The pages between the ends, half-open; every page when nothing is elided.
    let (low, high) = if elided {
        (
            current.saturating_sub(1).max(1),
            (current + 1).min(total - 2) + 1,
        )
    } else {
        (0, total)
    };
    let first = elided.then_some(Some(0));
    let gap_before = (elided && low > 1).then_some(None);
    let gap_after = (elided && high < total - 1).then_some(None);
    let last = elided.then(|| Some(total - 1));
    first
        .into_iter()
        .chain(gap_before)
        .chain((low..high).map(Some))
        .chain(gap_after)
        .chain(last)
}

/// shadcn's Pagination: previous, page numbers, and next. Pages are zero-based;
/// the labels are one-based.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Pagination {
    id: ElementId,
    page: usize,
    total: usize,
    on_change: Option<Handler<usize>>,
}

impl Pagination {
    /// Pagination over `total` pages on `page`. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, page: usize, total: usize) -> Self {
        Self {
            id: id.into(),
            page,
            total,
            on_change: None,
        }
    }

    /// Calls `handler` with the page to go to.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let page = self.page;
        let total = self.total;
        let go = |target: usize| {
            let handler = self.on_change.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                if let Some(handler) = &handler {
                    handler(&target, window, cx);
                }
            }
        };
        let numbers = page_window(page, total)
            .enumerate()
            .map(|(slot, entry)| match entry {
                Some(number) => Button::new((number + 1).to_string())
                    .variant(if number == page {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Icon)
                    .on_click(go(number))
                    .into_any_element(),
                None => div()
                    .id(("gap", slot))
                    .w(Measure::control(36.0))
                    .flex()
                    .justify_center()
                    .child("…")
                    .into_any_element(),
            });
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap(Measure::space(4.0))
            .child(
                Button::new(t!("‹ Previous"))
                    .variant(ButtonVariant::Ghost)
                    .enabled(page > 0)
                    .on_click(go(page.saturating_sub(1))),
            )
            .children(numbers)
            .child(
                Button::new(t!("Next ›"))
                    .variant(ButtonVariant::Ghost)
                    .enabled(page + 1 < total)
                    .on_click(go((page + 1).min(total.saturating_sub(1)))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::page_window;

    #[test]
    fn page_window_elides_distant_pages() {
        let pages = |current, total| page_window(current, total).collect::<Vec<_>>();
        assert_eq!(pages(0, 3), vec![Some(0), Some(1), Some(2)]);
        assert_eq!(
            pages(5, 20),
            vec![Some(0), None, Some(4), Some(5), Some(6), None, Some(19)]
        );
        assert_eq!(pages(0, 20), vec![Some(0), Some(1), None, Some(19)]);
        assert_eq!(pages(19, 20), vec![Some(0), None, Some(18), Some(19)]);
    }
}
