mod cell;
mod column_width;
mod contents;
mod interaction;
mod options;
mod preview;
mod render;
mod render_context;
mod render_header;
mod render_row;
mod resizable_columns;
mod resize_handles;
mod scrollbars;
pub mod table_row;
#[cfg(test)]
mod tests;

pub use column_width::*;
pub use interaction::*;
pub use render_context::{TableRenderContext, TableRowLook};
pub use render_header::render_table_header;
pub use render_row::render_table_row;
pub use resizable_columns::*;

use crate::handlers::ElementBuilder;
use crate::{
    AnyElement, App, Div, ElementId, IntoElement, RegisterComponent, Window,
    table_row::{IntoTableRow as _, TableRow},
};
use contents::{TableContents, UniformListData, VariableRowHeightListData};
use gpui::{ListState, Stateful, WeakEntity};
use std::{ops::Range, rc::Rc};

/// Represents an unchecked table row, which is a vector of elements.
/// Will be converted into `TableRow<T>` internally
pub type UncheckedTableRow<T> = Vec<T>;

/// Changes a row, which comes with its index, after the table drew it.
type RowMapper = Rc<dyn Fn((usize, Stateful<Div>), &mut Window, &mut App) -> AnyElement>;

/// A table component
#[derive(RegisterComponent, IntoElement)]
pub struct Table {
    row_look: TableRowLook,
    headers: Option<TableRow<AnyElement>>,
    rows: TableContents,
    interaction_state: Option<WeakEntity<TableInteractionState>>,
    column_width_config: ColumnWidthConfig,
    map_row: Option<RowMapper>,
    use_ui_font: bool,
    empty_table_callback: Option<ElementBuilder>,
    /// The number of columns in the table. Used to assert column numbers in `TableRow` collections
    cols: usize,
    disable_base_cell_style: bool,
    pinned_cols: usize,
    /// Optional per-column visibility mask. When set, it overrides any filter derived from the
    /// column width config. Columns whose entry is `true` are hidden.
    column_filter: Option<TableRow<bool>>,
}

impl Table {
    /// Creates a new table with the specified number of columns.
    #[must_use]
    pub fn new(cols: usize) -> Self {
        Self {
            cols,
            row_look: TableRowLook::default(),
            headers: None,
            rows: TableContents::Vec(Vec::new()),
            interaction_state: None,
            map_row: None,
            use_ui_font: true,
            empty_table_callback: None,
            disable_base_cell_style: false,
            column_width_config: ColumnWidthConfig::auto(),
            pinned_cols: 0,
            column_filter: None,
        }
    }

    /// Enables uniform list rendering.
    /// The provided function will be passed directly to the `uniform_list` element.
    /// Therefore, if this method is called, any calls to [`Table::row`] before or after
    /// this method is called will be ignored.
    #[must_use]
    pub fn uniform_list(
        mut self,
        id: impl Into<ElementId>,
        row_count: usize,
        render_item_fn: impl Fn(
            Range<usize>,
            &mut Window,
            &mut App,
        ) -> Vec<UncheckedTableRow<AnyElement>>
        + 'static,
    ) -> Self {
        self.rows = TableContents::UniformList(UniformListData {
            element_id: id.into(),
            row_count,
            render_list_of_rows_fn: Box::new(render_item_fn),
        });
        self
    }

    /// Enables rendering of tables with variable row heights, allowing each row to have its own height.
    ///
    /// This mode is useful for displaying content such as CSV data or multiline cells, where rows may not have uniform heights.
    /// It is generally slower than [`Table::uniform_list`] due to the need to measure each row individually, but it provides correct layout for non-uniform or multiline content.
    ///
    /// # Parameters
    /// - `row_count`: The total number of rows in the table.
    /// - `list_state`: The [`ListState`] used for managing scroll position and virtualization. This must be initialized and managed by the caller, and should be kept in sync with the number of rows.
    /// - `render_row_fn`: A closure that renders a single row, given the row index, a mutable reference to [`Window`], and a mutable reference to [`App`]. It should return an array of [`AnyElement`]s, one for each column.
    #[must_use]
    pub fn variable_row_height_list(
        mut self,
        row_count: usize,
        list_state: ListState,
        render_row_fn: impl Fn(usize, &mut Window, &mut App) -> UncheckedTableRow<AnyElement> + 'static,
    ) -> Self {
        self.rows = TableContents::VariableRowHeightList(VariableRowHeightListData {
            render_row_fn: Box::new(render_row_fn),
            list_state,
            row_count,
        });
        self
    }

    #[must_use]
    pub fn header(mut self, headers: UncheckedTableRow<impl IntoElement>) -> Self {
        self.headers = Some(
            headers
                .into_table_row(self.cols)
                .map(IntoElement::into_any_element),
        );
        self
    }

    #[must_use]
    pub fn row(mut self, items: UncheckedTableRow<impl IntoElement>) -> Self {
        if let Some(rows) = self.rows.rows_mut() {
            rows.push(
                items
                    .into_table_row(self.cols)
                    .map(IntoElement::into_any_element),
            );
        }
        self
    }

    /// Provide a callback that is invoked when the table is rendered without any rows
    #[must_use]
    pub fn empty_table_callback(
        mut self,
        callback: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.empty_table_callback = Some(Rc::new(callback));
        self
    }
}
