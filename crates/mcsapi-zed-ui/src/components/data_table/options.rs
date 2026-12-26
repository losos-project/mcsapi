//! The setters for how a [`Table`] looks and behaves.

use super::{ColumnWidthConfig, Table, TableInteractionState};
use crate::{AnyElement, App, Div, Window, table_row::TableRow};
use gpui::{DefiniteLength, Entity, Stateful};
use std::rc::Rc;

impl Table {
    /// Sets a per-column visibility mask. Columns whose entry is `true` are filtered out (hidden).
    ///
    /// This is useful when column visibility is driven by state that isn't part of the column
    /// width config (for example a `Static`/`Explicit` width config). When set, this overrides
    /// any filter derived from the column width config.
    #[must_use]
    pub fn column_filter(mut self, filter: TableRow<bool>) -> Self {
        self.column_filter = Some(filter);
        self
    }

    /// Disables based styling of row cell (paddings, text ellipsis, nowrap, etc), keeping width settings
    ///
    /// Doesn't affect base style of header cell.
    /// Doesn't remove overflow-hidden
    #[must_use]
    pub fn disable_base_style(mut self) -> Self {
        self.disable_base_cell_style = true;
        self
    }

    /// Enables row striping (alternating row colors)
    #[must_use]
    pub fn striped(mut self) -> Self {
        self.row_look.striped = true;
        self
    }

    /// Hides the border lines between rows
    #[must_use]
    pub fn hide_row_borders(mut self) -> Self {
        self.row_look.show_borders = false;
        self
    }

    /// Sets a fixed table width with auto column widths.
    ///
    /// This is a shorthand for `.width_config(ColumnWidthConfig::auto_with_table_width(width))`.
    /// For resizable columns or explicit column widths, use [`Table::width_config`] directly.
    #[must_use]
    pub fn width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.column_width_config = ColumnWidthConfig::auto_with_table_width(width);
        self
    }

    /// Sets the column width configuration for the table.
    #[must_use]
    pub fn width_config(mut self, config: ColumnWidthConfig) -> Self {
        self.column_width_config = config;
        self
    }

    /// Enables interaction (primarily scrolling) with the table.
    ///
    /// Vertical scrolling will be enabled by default if the table is taller than its container.
    ///
    /// Horizontal scrolling will only be enabled if a table width is set via [`ColumnWidthConfig`],
    /// otherwise the list will always shrink the table columns to fit their contents.
    #[must_use]
    pub fn interactable(mut self, interaction_state: &Entity<TableInteractionState>) -> Self {
        self.interaction_state = Some(interaction_state.downgrade());
        self
    }

    #[must_use]
    pub fn no_ui_font(mut self) -> Self {
        self.use_ui_font = false;
        self
    }

    /// Pins the first `n` columns so they remain visible during horizontal scrolling.
    ///
    /// Pinned columns are rendered in the same list item as scrollable columns, so row heights
    /// remain consistent across all columns including variable-height rows.
    /// Only supported when using `ColumnWidthConfig::Resizable`.
    #[must_use]
    pub fn pin_cols(mut self, n: usize) -> Self {
        self.pinned_cols = n;
        self
    }

    #[must_use]
    pub fn map_row(
        mut self,
        callback: impl Fn((usize, Stateful<Div>), &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.map_row = Some(Rc::new(callback));
        self
    }

    /// Hides the default hover background on table rows.
    /// Use this when you want to handle row hover styling manually via `map_row`.
    #[must_use]
    pub fn hide_row_hover(mut self) -> Self {
        self.row_look.show_hover = false;
        self
    }
}
