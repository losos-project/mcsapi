//! The column widths to show while a divider is being dragged.

use gpui::{AbsoluteLength, DefiniteLength, DragMoveEvent};
use mcsapi_nearest::Nearest;

use super::{
    DraggedColumn, RESIZE_DIVIDER_WIDTH, RedistributableColumnsState, TableResizeBehavior,
    is_column_hidden,
};
use crate::{Context, Window, components::data_table::table_row::TableRow, px};

impl RedistributableColumnsState {
    pub(super) fn on_drag_move(
        &mut self,
        drag_event: &DragMoveEvent<DraggedColumn>,
        hidden: Option<&TableRow<bool>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let drag_position = drag_event.event.position;
        let bounds = drag_event.bounds;
        let bounds_width = bounds.right() - bounds.left();
        if bounds_width <= px(0.) {
            return;
        }

        let rem_size = window.rem_size();
        let col_idx = drag_event.drag(cx).col_idx;

        let divider_width = Self::get_fraction(
            DefiniteLength::Absolute(AbsoluteLength::Pixels(px(RESIZE_DIVIDER_WIDTH))),
            bounds_width,
            rem_size,
        );

        let widths = self
            .committed_widths
            .map_ref(|length| Self::get_fraction(*length, bounds_width, rem_size));

        let drag_fraction = (drag_position.x - bounds.left()) / bounds_width;

        let widths = Self::compute_drag_preview(
            widths,
            &self.resize_behavior,
            hidden,
            col_idx,
            drag_fraction,
            divider_width,
        );

        self.preview_widths = widths.map(DefiniteLength::Fraction);
    }

    /// Computes the preview column fractions produced by dragging the divider after `col_idx`
    /// to `drag_fraction` (the cursor's x position expressed as a fraction of the container
    /// width). `divider_width` is the resize-divider width as a fraction of the container.
    ///
    /// The on-screen layout only contains the visible columns, with the hidden columns' width
    /// budget redistributed across them (see [`redistribute_hidden_widths`]), so the geometry
    /// here is done in that visible/redistributed space: the raw `widths` are compacted to the
    /// visible columns and scaled to match the rendered layout, the drag is applied there (which
    /// also makes neighbor propagation skip hidden columns), and the result is mapped back to
    /// the raw widths, leaving hidden columns untouched.
    ///
    /// Extracted as a pure function so the drag math can be unit tested, mirroring the
    /// `drag_column_handle` / `propagate_resize_diff` helpers.
    pub(crate) fn compute_drag_preview(
        mut widths: TableRow<f32>,
        resize_behavior: &TableRow<TableResizeBehavior>,
        hidden: Option<&TableRow<bool>>,
        col_idx: usize,
        drag_fraction: f32,
        divider_width: f32,
    ) -> TableRow<f32> {
        let visible_cols: Vec<usize> = (0..widths.cols())
            .filter(|idx| !is_column_hidden(hidden, *idx))
            .collect();

        // Dividers are only rendered after visible columns, so a hidden `col_idx` should be
        // impossible; bail out rather than resizing the wrong column.
        let Some(divider_position) = visible_cols.iter().position(|&idx| idx == col_idx) else {
            return widths;
        };

        let total_sum: f32 = widths.as_slice().iter().sum();
        let visible_sum: f32 = visible_cols.iter().map(|&idx| widths[idx]).sum();
        // The drag only moves width between visible columns, so `visible_sum` (and therefore
        // this scale) is the same before and after the drag, making the mapping back exact.
        let scale = if visible_sum > 0.0 {
            total_sum / visible_sum
        } else {
            1.0
        };

        let mut rendered_widths = TableRow::from_vec(
            visible_cols
                .iter()
                .map(|&idx| widths[idx] * scale)
                .collect(),
            visible_cols.len(),
        );
        let rendered_behavior = TableRow::from_vec(
            visible_cols
                .iter()
                .map(|&idx| resize_behavior[idx])
                .collect(),
            visible_cols.len(),
        );

        let mut col_position = 0.0;
        for length in &rendered_widths[0..=divider_position] {
            col_position += length + divider_width;
        }

        let mut total_length_ratio = col_position;
        for length in &rendered_widths[divider_position + 1..] {
            total_length_ratio += length;
        }
        let cols = rendered_behavior.cols();
        let dividers_to_the_right: f32 = (cols - 1 - divider_position).nearest();
        total_length_ratio += dividers_to_the_right * divider_width;

        let drag_fraction = drag_fraction * total_length_ratio;
        let diff = drag_fraction - col_position - divider_width / 2.0;

        Self::drag_column_handle(
            diff,
            divider_position,
            &mut rendered_widths,
            &rendered_behavior,
        );

        for (visible_position, &idx) in visible_cols.iter().enumerate() {
            widths[idx] = rendered_widths[visible_position] / scale;
        }

        widths
    }
}
