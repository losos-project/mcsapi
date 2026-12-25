//! What the header and every row need to know about their table to be drawn.

use super::Table;
use crate::{AnyElement, App, Div, Window, redistribute_hidden_widths, table_row::TableRow};
use gpui::{Length, ScrollHandle, Stateful};
use std::rc::Rc;

#[derive(Clone)]
pub struct TableRenderContext {
    pub striped: bool,
    pub show_row_borders: bool,
    pub show_row_hover: bool,
    pub total_row_count: usize,
    pub column_widths: Option<TableRow<Length>>,
    pub map_row: Option<Rc<dyn Fn((usize, Stateful<Div>), &mut Window, &mut App) -> AnyElement>>,
    pub use_ui_font: bool,
    pub disable_base_cell_style: bool,
    pub pinned_cols: usize,
    /// Per-column visibility mask. When `Some`, columns whose entry is `true` are filtered
    /// out (hidden) and not rendered. Indices map to the table's original column positions.
    pub column_filter: Option<TableRow<bool>>,
    /// Scroll handle shared by all scrollable sections in rows and headers.
    /// When `pinned_cols > 0`, each row's scrollable section tracks this handle so all rows
    /// scroll together without requiring per-scroll re-renders.
    pub h_scroll_handle: Option<ScrollHandle>,
}

impl TableRenderContext {
    pub(super) fn new(table: &Table, h_scroll_handle: Option<ScrollHandle>, cx: &App) -> Self {
        Self {
            striped: table.striped,
            show_row_borders: table.show_row_borders,
            show_row_hover: table.show_row_hover,
            total_row_count: table.rows.len(),
            column_widths: table
                .column_width_config
                .widths_to_render(cx)
                .map(|widths| redistribute_hidden_widths(&widths, table.column_filter.as_ref())),
            map_row: table.map_row.clone(),
            use_ui_font: table.use_ui_font,
            disable_base_cell_style: table.disable_base_cell_style,
            pinned_cols: table.pinned_cols,
            column_filter: table.column_filter.clone(),
            h_scroll_handle,
        }
    }

    #[must_use]
    pub fn for_column_widths(column_widths: Option<TableRow<Length>>, use_ui_font: bool) -> Self {
        Self {
            striped: false,
            show_row_borders: true,
            show_row_hover: true,
            total_row_count: 0,
            column_widths,
            map_row: None,
            use_ui_font,
            disable_base_cell_style: false,
            pinned_cols: 0,
            column_filter: None,
            h_scroll_handle: None,
        }
    }

    /// Sets the per-column visibility mask. Columns whose entry is `true` are hidden.
    #[must_use]
    pub fn with_column_filter(mut self, column_filter: Option<TableRow<bool>>) -> Self {
        self.column_filter = column_filter;
        self
    }
}

/// Returns `true` when the column at `col_idx` should be rendered (i.e. not filtered out).
pub(super) fn column_is_visible(filter: &Option<TableRow<bool>>, col_idx: usize) -> bool {
    filter
        .as_ref()
        .is_none_or(|mask| !mask.get(col_idx).copied().unwrap_or(false))
}

/// True when the table should render a pinned section and a separate scrollable section.
/// `pinned_cols == 0` and `pinned_cols >= cols` both fall back to a single-section layout.
pub(super) fn is_pinned_layout(pinned_cols: usize, cols: usize) -> bool {
    pinned_cols > 0 && pinned_cols < cols
}
