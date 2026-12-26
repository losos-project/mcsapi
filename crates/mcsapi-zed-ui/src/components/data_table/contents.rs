//! The rows of a table: all at once, or fetched as they scroll into view.

use super::{TableInteractionState, TableRenderContext, UncheckedTableRow, render_table_row};
use crate::{
    AnyElement, App, Div, ElementId, FluentBuilder as _, ParentElement, Styled, Window, div,
    table_row::{IntoTableRow as _, TableRow},
};
use gpui::{
    Entity, ListHorizontalSizingBehavior, ListSizingBehavior, ListState, list, uniform_list,
};
use std::ops::Range;

/// Makes the cells of each row in a range.
type RowsBuilder =
    Box<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<UncheckedTableRow<AnyElement>>>;

/// Makes the cells of one row.
type RowBuilder = Box<dyn Fn(usize, &mut Window, &mut App) -> UncheckedTableRow<AnyElement>>;

pub(super) struct UniformListData {
    pub(super) render_list_of_rows_fn: RowsBuilder,
    pub(super) element_id: ElementId,
    pub(super) row_count: usize,
}

pub(super) struct VariableRowHeightListData {
    /// Unlike `UniformList`, this closure renders only single row, allowing each one to have its own height
    pub(super) render_row_fn: RowBuilder,
    pub(super) list_state: ListState,
    pub(super) row_count: usize,
}

pub(super) enum TableContents {
    Vec(Vec<TableRow<AnyElement>>),
    UniformList(UniformListData),
    VariableRowHeightList(VariableRowHeightListData),
}

impl TableContents {
    pub(super) fn rows_mut(&mut self) -> Option<&mut Vec<TableRow<AnyElement>>> {
        match self {
            TableContents::Vec(rows) => Some(rows),
            TableContents::UniformList(_) | TableContents::VariableRowHeightList(_) => None,
        }
    }

    pub(super) fn len(&self) -> usize {
        match self {
            TableContents::Vec(rows) => rows.len(),
            TableContents::UniformList(data) => data.row_count,
            TableContents::VariableRowHeightList(data) => data.row_count,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Draws the rows in a box that fills the table.
    pub(super) fn render(
        self,
        cols: usize,
        table_context: TableRenderContext,
        horizontal_sizing: ListHorizontalSizingBehavior,
        interaction_state: Option<&Entity<TableInteractionState>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let parent = div().flex_grow_1().w_full().relative().overflow_hidden();

        match self {
            TableContents::Vec(items) => {
                parent.children(items.into_iter().enumerate().map(|(index, row)| {
                    div().child(render_table_row(
                        index,
                        row,
                        table_context.clone(),
                        window,
                        cx,
                    ))
                }))
            }
            TableContents::UniformList(uniform_list_data) => parent.child(
                uniform_list(uniform_list_data.element_id, uniform_list_data.row_count, {
                    let render_item_fn = uniform_list_data.render_list_of_rows_fn;
                    move |range: Range<usize>, window, cx| {
                        let elements = render_item_fn(range.clone(), window, cx)
                            .into_iter()
                            .map(|raw_row| raw_row.into_table_row(cols))
                            .collect::<Vec<_>>();
                        elements
                            .into_iter()
                            .zip(range)
                            .map(|(row, row_index)| {
                                render_table_row(row_index, row, table_context.clone(), window, cx)
                            })
                            .collect()
                    }
                })
                .size_full()
                .flex_grow_1()
                .with_sizing_behavior(ListSizingBehavior::Auto)
                .with_horizontal_sizing_behavior(horizontal_sizing)
                .when_some(interaction_state, |this, state| {
                    this.track_scroll(&state.read_with(cx, |s, _| s.scroll_handle.clone()))
                }),
            ),
            TableContents::VariableRowHeightList(variable_list_data) => parent.child(
                list(variable_list_data.list_state.clone(), {
                    let render_item_fn = variable_list_data.render_row_fn;
                    move |row_index: usize, window: &mut Window, cx: &mut App| {
                        let row = render_item_fn(row_index, window, cx).into_table_row(cols);
                        render_table_row(row_index, row, table_context.clone(), window, cx)
                    }
                })
                .size_full()
                .flex_grow_1()
                .with_sizing_behavior(ListSizingBehavior::Auto),
            ),
        }
    }
}
