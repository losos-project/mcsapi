//! How a [`Table`] is put together.

use super::scrollbars::render_with_scrollbars;
use super::{
    ColumnWidthConfig, ResizableColumnsState, Table, TableRenderContext, contents::TableContents,
    render_context::is_pinned_layout, render_table_header,
    resize_handles::render_resize_handles_resizable,
};
use crate::{
    AnyElement, App, Div, DraggedColumn, FluentBuilder as _, HeaderResizeInfo, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Styled, StyledExt as _, Window,
    bind_redistributable_columns, div, h_flex, px, render_redistributable_columns_resize_handles,
};
use gpui::{Entity, ListHorizontalSizingBehavior, ScrollHandle, WeakEntity};

impl RenderOnce for Table {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction_state = self
            .interaction_state
            .as_ref()
            .and_then(WeakEntity::upgrade);
        let uses_pinned_layout = is_pinned_layout(self.pinned_cols, self.cols);
        let pinned_cols = if uses_pinned_layout {
            self.pinned_cols
        } else {
            0
        };

        // Shared by every row's scrollable section so they scroll in lockstep, and read by
        // on_drag_move to compensate drag_x for the horizontal scroll offset.
        let h_scroll_handle = interaction_state
            .as_ref()
            .filter(|_| uses_pinned_layout)
            .map(|state| state.read(cx).horizontal_scroll_handle.clone());

        let table_context = TableRenderContext::new(&self, h_scroll_handle.clone(), cx);

        // Pinned mode sizes each row internally, so no fixed table_width or h_scroll_container.
        let (table_width, horizontal_sizing) = if uses_pinned_layout {
            (None, ListHorizontalSizingBehavior::FitList)
        } else {
            let config = &self.column_width_config;
            (
                config.table_width(window, cx),
                config.list_horizontal_sizing(window, cx),
            )
        };

        // Only a table with a state can be scrolled, and its columns dragged.
        let resizing = interaction_state
            .as_ref()
            .and_then(|_| self.column_resizing(pinned_cols, h_scroll_handle.as_ref(), window, cx));
        let (header_resize_info, resize_handles) = resizing.unzip();
        let empty_table_callback = self
            .empty_table_callback
            .take()
            .filter(|_| self.rows.is_empty());
        let variable_list_state = match &self.rows {
            TableContents::VariableRowHeightList(data) => Some(data.list_state.clone()),
            TableContents::Vec(_) | TableContents::UniformList(_) => None,
        };

        let table = div()
            .when_some(table_width, gpui::Styled::w)
            .h_full()
            .v_flex()
            .when_some(self.headers.take(), |this, headers| {
                this.child(render_table_header(
                    headers,
                    table_context.clone(),
                    header_resize_info,
                    interaction_state.as_ref().map(Entity::entity_id),
                    cx,
                ))
            })
            .when(interaction_state.is_some(), |this| {
                self.with_column_dragging(this, h_scroll_handle)
            })
            .child(
                self.rows
                    .render(
                        self.cols,
                        table_context,
                        horizontal_sizing,
                        interaction_state.as_ref(),
                        window,
                        cx,
                    )
                    .when_some(resize_handles, gpui::ParentElement::child),
            )
            .when_some(empty_table_callback, |this, callback| {
                this.child(
                    h_flex()
                        .size_full()
                        .p_3()
                        .items_start()
                        .justify_center()
                        .child(callback(window, cx)),
                )
            });

        let Some(state) = interaction_state.as_ref() else {
            return table.into_any_element();
        };
        render_with_scrollbars(
            table,
            state,
            variable_list_state.as_ref(),
            self.column_width_config.resizable_columns(),
            pinned_cols,
            window,
            cx,
        )
    }
}

impl Table {
    /// What the header needs to reset a column, and the handles over the rows that drag one.
    fn column_resizing(
        &self,
        pinned_cols: usize,
        h_scroll_handle: Option<&ScrollHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<(HeaderResizeInfo, AnyElement)> {
        match &self.column_width_config {
            ColumnWidthConfig::Static { .. } => None,
            ColumnWidthConfig::Redistributable { columns_state, .. } => Some((
                HeaderResizeInfo::from_redistributable(columns_state, cx),
                render_redistributable_columns_resize_handles(
                    columns_state,
                    self.column_filter.as_ref(),
                    window,
                    cx,
                ),
            )),
            ColumnWidthConfig::Resizable(columns) => Some((
                HeaderResizeInfo::from_resizable(columns, cx),
                render_resize_handles_resizable(columns, pinned_cols, h_scroll_handle, window, cx),
            )),
        }
    }

    /// Lets `table` follow a handle that is dragged over it.
    fn with_column_dragging(&self, table: Div, h_scroll_handle: Option<ScrollHandle>) -> Div {
        match &self.column_width_config {
            ColumnWidthConfig::Static { .. } => table,
            ColumnWidthConfig::Redistributable { columns_state, .. } => {
                bind_redistributable_columns(
                    table,
                    columns_state.clone(),
                    self.column_filter.clone(),
                )
            }
            ColumnWidthConfig::Resizable(columns) => {
                Self::with_resizable_columns(table, columns.clone(), h_scroll_handle)
            }
        }
    }

    fn with_resizable_columns(
        table: Div,
        columns: Entity<ResizableColumnsState>,
        h_scroll_handle: Option<ScrollHandle>,
    ) -> Div {
        table.on_drag_move::<DraggedColumn>(move |event, window, cx| {
            if event.drag(cx).state_id != columns.entity_id() {
                return;
            }
            let h_scroll_offset = h_scroll_handle
                .as_ref()
                .map_or(px(0.), |handle| handle.offset().x);
            columns.update(cx, |state, cx| {
                state.on_drag_move(event, h_scroll_offset, window, cx);
            });
        })
    }
}
