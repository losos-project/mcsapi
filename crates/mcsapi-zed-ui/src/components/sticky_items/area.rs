//! Lays out the sticky rows and their decorations.

use gpui::{AnyElement, App, AvailableSpace, Bounds, Pixels, Point, Window, point, px, size};
use smallvec::SmallVec;

use super::StickyItemsDecoration;

/// Where the sticky rows and their decorations are drawn.
pub(super) struct StickyArea {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) scroll_offset: Point<Pixels>,
    pub(super) item_height: Pixels,
    /// How far the next item has pushed the last sticky row up.
    pub(super) drifting_y_offset: Pixels,
}

impl StickyArea {
    fn row_origin(&self, ix: usize) -> Point<Pixels> {
        self.origin_at(self.item_height * ix)
    }

    /// The origin of the row that drifts, which comes after `ix` rows that stay.
    fn drifting_row_origin(&self, ix: usize) -> Point<Pixels> {
        self.origin_at(self.item_height * ix + self.drifting_y_offset)
    }

    /// The point that is `y` below the start of the sticky rows.
    fn origin_at(&self, y: Pixels) -> Point<Pixels> {
        self.bounds.origin - point(px(0.), self.scroll_offset.y) + point(px(0.), y)
    }

    fn available_space(&self, height: Pixels) -> gpui::Size<AvailableSpace> {
        size(
            AvailableSpace::Definite(self.bounds.size.width + self.scroll_offset.x.abs()),
            AvailableSpace::Definite(height),
        )
    }

    /// Returns the last decoration of the drifting row, and each decoration of the other rows.
    pub(super) fn layout_decorations(
        &self,
        decorations: &[Box<dyn StickyItemsDecoration>],
        drifting_indent: Option<usize>,
        rest_indents: &SmallVec<[usize; 8]>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Option<AnyElement>, SmallVec<[AnyElement; 1]>) {
        let mut drifting_decoration = None;
        let mut rest_decorations = SmallVec::new();

        for decoration in decorations {
            if let Some(drifting_indent) = drifting_indent {
                let origin = self.drifting_row_origin(rest_indents.len());
                let indents = SmallVec::from_iter([drifting_indent]);
                drifting_decoration = Some(self.layout_decoration(
                    decoration.as_ref(),
                    &indents,
                    origin,
                    origin,
                    window,
                    cx,
                ));
            }

            if !rest_indents.is_empty() {
                rest_decorations.push(self.layout_decoration(
                    decoration.as_ref(),
                    rest_indents,
                    self.row_origin(0),
                    self.bounds.origin,
                    window,
                    cx,
                ));
            }
        }

        (drifting_decoration, rest_decorations)
    }

    /// Computes a decoration for rows that start at `rows_origin`, and prepaints it at `origin`.
    fn layout_decoration(
        &self,
        decoration: &dyn StickyItemsDecoration,
        indents: &SmallVec<[usize; 8]>,
        rows_origin: Point<Pixels>,
        origin: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let mut element = decoration.compute(
            indents,
            Bounds::new(rows_origin, self.bounds.size),
            self.scroll_offset,
            self.item_height,
            window,
            cx,
        );
        element.layout_as_root(self.available_space(self.bounds.size.height), window, cx);
        element.prepaint_at(origin, window, cx);
        element
    }

    pub(super) fn layout_rows(
        &self,
        mut drifting_element: Option<AnyElement>,
        mut rest_elements: SmallVec<[AnyElement; 8]>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Option<AnyElement>, SmallVec<[AnyElement; 8]>) {
        let available_space = self.available_space(self.item_height);

        // order of prepaint is important here
        // mouse events checks hitboxes in reverse insertion order
        if let Some(drifting_element) = &mut drifting_element {
            let origin = self.drifting_row_origin(rest_elements.len());
            drifting_element.layout_as_root(available_space, window, cx);
            drifting_element.prepaint_at(origin, window, cx);
        }

        for (ix, element) in rest_elements.iter_mut().enumerate() {
            element.layout_as_root(available_space, window, cx);
            element.prepaint_at(self.row_origin(ix), window, cx);
        }

        (drifting_element, rest_elements)
    }
}
