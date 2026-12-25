//! How a [`Table`] is put together.

use super::scrollbars::render_with_scrollbars;
use super::{
    ColumnWidthConfig, Table, TableRenderContext, contents::TableContents,
    render_context::is_pinned_layout, render_table_header,
    resize_handles::render_resize_handles_resizable,
};
use crate::{
    App, DraggedColumn, FluentBuilder as _, HeaderResizeInfo, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Styled, StyledExt as _, Window, bind_redistributable_columns, div,
    h_flex, px, render_redistributable_columns_resize_handles,
};
use gpui::{Entity, ListHorizontalSizingBehavior};

impl RenderOnce for Table {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction_state = self
            .interaction_state
            .clone()
            .and_then(|state| state.upgrade());
        let uses_pinned_layout = is_pinned_layout(self.pinned_cols, self.cols);
        let pinned_cols = if uses_pinned_layout {
            self.pinned_cols
        } else {
            0
        };

        // Shared by every row's scrollable section so they scroll in lockstep, and read by
        // on_drag_move to compensate drag_x for the horizontal scroll offset.
        let h_scroll_handle = if uses_pinned_layout {
            interaction_state
                .as_ref()
                .map(|s| s.read(cx).horizontal_scroll_handle.clone())
        } else {
            None
        };

        let table_context = TableRenderContext::new(&self, h_scroll_handle.clone(), cx);

        let header_resize_info =
            interaction_state
                .as_ref()
                .and_then(|_| match &self.column_width_config {
                    ColumnWidthConfig::Redistributable { columns_state, .. } => {
                        Some(HeaderResizeInfo::from_redistributable(columns_state, cx))
                    }
                    ColumnWidthConfig::Resizable(entity) => {
                        Some(HeaderResizeInfo::from_resizable(entity, cx))
                    }
                    _ => None,
                });

        // Pinned mode sizes each row internally, so no fixed table_width or h_scroll_container.
        let table_width = if uses_pinned_layout {
            None
        } else {
            self.column_width_config.table_width(window, cx)
        };

        let horizontal_sizing = if uses_pinned_layout {
            ListHorizontalSizingBehavior::FitList
        } else {
            self.column_width_config.list_horizontal_sizing(window, cx)
        };

        let no_rows_rendered = self.rows.is_empty();
        let variable_list_state = if let TableContents::VariableRowHeightList(data) = &self.rows {
            Some(data.list_state.clone())
        } else {
            None
        };

        let (redistributable_entity, resizable_entity, resize_handles) =
            if let Some(_) = interaction_state.as_ref() {
                match &self.column_width_config {
                    ColumnWidthConfig::Redistributable { columns_state, .. } => (
                        Some(columns_state.clone()),
                        None,
                        Some(render_redistributable_columns_resize_handles(
                            columns_state,
                            self.column_filter.as_ref(),
                            window,
                            cx,
                        )),
                    ),
                    ColumnWidthConfig::Resizable(entity) => (
                        None,
                        Some(entity.clone()),
                        Some(render_resize_handles_resizable(
                            entity,
                            pinned_cols,
                            h_scroll_handle.as_ref(),
                            window,
                            cx,
                        )),
                    ),
                    _ => (None, None, None),
                }
            } else {
                (None, None, None)
            };

        let is_resizable = resizable_entity.is_some();

        let table = div()
            .when_some(table_width, |this, width| this.w(width))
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
            .when_some(redistributable_entity, |this, widths| {
                bind_redistributable_columns(this, widths, self.column_filter.clone())
            })
            .when_some(resizable_entity, |this, entity| {
                let scroll_handle_for_drag = h_scroll_handle.clone();
                this.on_drag_move::<DraggedColumn>(move |event, window, cx| {
                    if event.drag(cx).state_id != entity.entity_id() {
                        return;
                    }
                    let h_scroll_offset = scroll_handle_for_drag
                        .as_ref()
                        .map(|h| h.offset().x)
                        .unwrap_or(px(0.));
                    entity.update(cx, |state, cx| {
                        state.on_drag_move(event, h_scroll_offset, window, cx)
                    });
                })
            })
            .child({
                let content = div()
                    .flex_grow_1()
                    .w_full()
                    .relative()
                    .overflow_hidden()
                    .map(|parent| {
                        self.rows.render_into(
                            parent,
                            self.cols,
                            table_context,
                            horizontal_sizing,
                            interaction_state.as_ref(),
                            window,
                            cx,
                        )
                    })
                    .when_some(resize_handles, |parent, handles| parent.child(handles));

                content.into_any_element()
            })
            .when_some(
                no_rows_rendered
                    .then_some(self.empty_table_callback)
                    .flatten(),
                |this, callback| {
                    this.child(
                        h_flex()
                            .size_full()
                            .p_3()
                            .items_start()
                            .justify_center()
                            .child(callback(window, cx)),
                    )
                },
            );

        if let Some(state) = interaction_state.as_ref() {
            render_with_scrollbars(
                table,
                state,
                self.column_width_config,
                variable_list_state,
                is_resizable,
                uses_pinned_layout,
                pinned_cols,
                window,
                cx,
            )
        } else {
            table.into_any_element()
        }
    }
}
