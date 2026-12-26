//! How the header is drawn.

use super::{
    TableRenderContext,
    cell::render_header_cell,
    render_context::{column_is_visible, is_pinned_layout},
};
use crate::{
    ActiveTheme as _, AnyElement, App, Div, FluentBuilder as _, HeaderResizeInfo,
    InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, h_flex,
    table_row::{IntoTableRow as _, TableRow},
};
use gpui::{EntityId, Length, Stateful};

pub fn render_table_header(
    headers: TableRow<impl IntoElement>,
    table_context: TableRenderContext,
    resize_info: Option<HeaderResizeInfo>,
    entity_id: Option<EntityId>,
    cx: &mut App,
) -> AnyElement {
    let cols = headers.cols();
    let column_widths = table_context
        .column_widths
        .map_or(vec![None; cols].into_table_row(cols), |widths| {
            widths.map(Some)
        });

    let element_id = entity_id
        .map(|entity| entity.to_string())
        .unwrap_or_default();

    let cells = HeaderCells {
        shared_element_id: format!("table-{element_id}").into(),
        resize_info,
        use_ui_font: table_context.use_ui_font,
    };
    let pinned_cols = table_context.pinned_cols;
    let column_filter = table_context.column_filter.as_ref();

    let outer = h_flex()
        .py_1()
        .w_full()
        .border_b_1()
        .border_color(cx.theme().colors().border_variant);

    // Keep the original column index alongside each visible header so that resize info
    // (which is indexed by original column position) stays correct after filtering.
    let mut visible: Vec<HeaderCell> = headers
        .into_vec()
        .into_iter()
        .zip(column_widths.into_vec())
        .enumerate()
        .filter(|(idx, _)| column_is_visible(column_filter, *idx))
        .map(|(idx, (header, width))| (idx, header.into_any_element(), width))
        .collect();

    if !is_pinned_layout(pinned_cols, cols) {
        return outer.children(cells.render(visible, cx)).into_any_element();
    }

    let pinned_visible = (0..pinned_cols)
        .filter(|&idx| column_is_visible(column_filter, idx))
        .count();
    let scrollable = visible.split_off(pinned_visible);

    let pinned_section = div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .children(cells.render(visible, cx));
    let scrollable_section = div()
        .id("table-header-scrollable")
        .flex_grow_1()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .flex()
        .child(
            div()
                .flex()
                .flex_row()
                .children(cells.render(scrollable, cx)),
        )
        .when_some(table_context.h_scroll_handle.as_ref(), |this, handle| {
            this.track_scroll(handle)
        });

    outer
        .child(pinned_section)
        .child(scrollable_section)
        .into_any_element()
}

/// The column that a header is for, the header, and the width of the column.
type HeaderCell = (usize, AnyElement, Option<Length>);

/// What the cells of one header have in common.
struct HeaderCells {
    shared_element_id: SharedString,
    resize_info: Option<HeaderResizeInfo>,
    use_ui_font: bool,
}

impl HeaderCells {
    fn render(&self, cells: Vec<HeaderCell>, cx: &App) -> Vec<Stateful<Div>> {
        cells
            .into_iter()
            .map(|(header_idx, header, width)| {
                render_header_cell(
                    header,
                    width,
                    header_idx,
                    &self.shared_element_id,
                    self.resize_info.as_ref(),
                    self.use_ui_font,
                    cx,
                )
            })
            .collect()
    }
}
