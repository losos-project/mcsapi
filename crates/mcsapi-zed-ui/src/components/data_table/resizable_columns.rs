//! Columns that each have their own width, like a spreadsheet's.

use crate::{
    Context, DraggedColumn, Pixels, TableResizeBehavior, Window, px,
    table_row::{IntoTableRow as _, TableRow},
};
use gpui::{AbsoluteLength, DragMoveEvent};

/// State for independently resizable columns (spreadsheet-style).
///
/// Each column has its own absolute width; dragging a resize handle changes only
/// that column's width, growing or shrinking the overall table width.
pub struct ResizableColumnsState {
    pub(super) initial_widths: TableRow<AbsoluteLength>,
    pub(super) widths: TableRow<AbsoluteLength>,
    pub(super) resize_behavior: TableRow<TableResizeBehavior>,
}

impl ResizableColumnsState {
    pub fn new(
        cols: usize,
        initial_widths: Vec<impl Into<AbsoluteLength>>,
        resize_behavior: Vec<TableResizeBehavior>,
    ) -> Self {
        let widths: TableRow<AbsoluteLength> = initial_widths
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>()
            .into_table_row(cols);
        Self {
            initial_widths: widths.clone(),
            widths,
            resize_behavior: resize_behavior.into_table_row(cols),
        }
    }

    #[must_use]
    pub fn cols(&self) -> usize {
        self.widths.cols()
    }

    #[must_use]
    pub fn resize_behavior(&self) -> &TableRow<TableResizeBehavior> {
        &self.resize_behavior
    }

    pub(crate) fn on_drag_move(
        &mut self,
        drag_event: &DragMoveEvent<DraggedColumn>,
        h_scroll_offset: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let col_idx = drag_event.drag(cx).col_idx;
        // h_scroll_offset is negative when scrolled right; subtracting it maps drag_x to the
        // column's natural (unscrolled) position. Only scrollable columns reach this path —
        // pinned dividers are rendered non-interactive.
        let drag_x = drag_event.event.position.x - drag_event.bounds.left() - h_scroll_offset;
        self.drag_to(col_idx, drag_x, window.rem_size());
        cx.notify();
    }

    /// Resizes `col_idx` such that its right edge sits at `drag_x`, where `drag_x` is in the
    /// column-strip's natural (unscrolled) coordinate space, relative to its left edge.
    pub(crate) fn drag_to(&mut self, col_idx: usize, drag_x: Pixels, rem_size: Pixels) {
        let left_edge: Pixels = self.widths.as_slice()[..col_idx]
            .iter()
            .map(|width| width.to_pixels(rem_size))
            .fold(px(0.), |acc, x| acc + x);

        let new_width = drag_x - left_edge;
        let new_width = self.apply_min_size(new_width, self.resize_behavior[col_idx], rem_size);

        self.widths[col_idx] = AbsoluteLength::Pixels(new_width);
    }

    pub fn set_column_configuration(
        &mut self,
        col_idx: usize,
        width: impl Into<AbsoluteLength>,
        resize_behavior: TableResizeBehavior,
    ) {
        let width = width.into();
        self.initial_widths[col_idx] = width;
        self.widths[col_idx] = width;
        self.resize_behavior[col_idx] = resize_behavior;
    }

    pub fn reset_column_to_initial_width(&mut self, col_idx: usize) {
        self.widths[col_idx] = self.initial_widths[col_idx];
    }

    #[must_use]
    pub fn pinned_width(&self, pinned_cols: usize, rem_size: Pixels) -> Pixels {
        self.widths[..pinned_cols]
            .iter()
            .map(|w| w.to_pixels(rem_size))
            .fold(px(0.), |acc, x| acc + x)
    }

    #[must_use]
    pub fn scrollable_width(&self, pinned_cols: usize, rem_size: Pixels) -> Pixels {
        self.widths[pinned_cols..]
            .iter()
            .map(|w| w.to_pixels(rem_size))
            .fold(px(0.), |acc, x| acc + x)
    }

    fn apply_min_size(
        &self,
        width: Pixels,
        behavior: TableResizeBehavior,
        rem_size: Pixels,
    ) -> Pixels {
        match behavior.min_size() {
            Some(min_rems) => {
                let min_px = rem_size * min_rems;
                width.max(min_px)
            }
            None => width,
        }
    }
}
