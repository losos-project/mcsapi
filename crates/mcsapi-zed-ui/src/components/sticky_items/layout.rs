//! Works out which items stick to the top of the list, and where they go.

use std::ops::Range;

use gpui::{AnyElement, App, Bounds, IntoElement, Pixels, Point, UniformListDecoration, Window};
use smallvec::SmallVec;

use super::{
    StickyCandidate, StickyItems, anchor::find_sticky_anchor, area::StickyArea,
    element::StickyItemsElement,
};

impl<T> UniformListDecoration for StickyItems<T>
where
    T: StickyCandidate + Clone + 'static,
{
    fn compute(
        &self,
        visible_range: Range<usize>,
        bounds: Bounds<Pixels>,
        scroll_offset: Point<Pixels>,
        item_height: Pixels,
        _item_count: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let entries = (self.compute_fn)(visible_range.clone(), window, cx);

        let Some(sticky_anchor) = find_sticky_anchor(&entries, visible_range.start) else {
            return StickyItemsElement {
                drifting_element: None,
                drifting_decoration: None,
                rest_elements: SmallVec::new(),
                rest_decorations: SmallVec::new(),
            }
            .into_any_element();
        };

        let drifting = sticky_anchor.drifting;
        let anchor_top = item_height * (sticky_anchor.index + 1);
        let anchor_depth = sticky_anchor.entry.depth();
        let mut elements = (self.render_fn)(sticky_anchor.entry, window, cx);
        let items_count = elements.len();

        let mut indents: SmallVec<[usize; 8]> = (0..items_count)
            .map(|ix| anchor_depth.saturating_sub(items_count.saturating_sub(ix)))
            .collect();

        let drifting_y_offset = if drifting {
            let scroll_top = -scroll_offset.y;
            let sticky_area_height = item_height * items_count;
            (anchor_top - scroll_top - sticky_area_height).min(Pixels::ZERO)
        } else {
            Pixels::ZERO
        };

        let drifting_indent = if drifting { indents.pop() } else { None };
        let drifting_element = if drifting { elements.pop() } else { None };

        let area = StickyArea {
            bounds,
            scroll_offset,
            item_height,
            drifting_y_offset,
        };
        let (drifting_decoration, rest_decorations) =
            area.layout_decorations(&self.decorations, drifting_indent, &indents, window, cx);
        let (drifting_element, rest_elements) =
            area.layout_rows(drifting_element, elements, window, cx);

        StickyItemsElement {
            drifting_element,
            drifting_decoration,
            rest_elements,
            rest_decorations,
        }
        .into_any_element()
    }
}
