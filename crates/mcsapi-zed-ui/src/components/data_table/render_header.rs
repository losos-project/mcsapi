//! How the header is drawn.

use super::{
    TableRenderContext,
    cell::render_header_cell,
    render_context::{column_is_visible, is_pinned_layout},
};
use crate::{
    ActiveTheme as _, AnyElement, App, HeaderResizeInfo, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, h_flex,
    table_row::{IntoTableRow as _, TableRow},
};
use gpui::{EntityId, Length};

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

    let shared_element_id: SharedString = format!("table-{}", element_id).into();
    let pinned_cols = table_context.pinned_cols;

    let outer = h_flex()
        .py_1()
        .w_full()
        .border_b_1()
        .border_color(cx.theme().colors().border_variant);

    let use_ui_font = table_context.use_ui_font;
    let resize_info_ref = resize_info.as_ref();
    let column_filter = &table_context.column_filter;

    if is_pinned_layout(pinned_cols, cols) {
        let headers_vec: Vec<AnyElement> = headers
            .into_vec()
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect();
        let widths_vec: Vec<Option<Length>> = column_widths.into_vec();

        // Keep the original column index alongside each visible header so that resize info
        // (which is indexed by original column position) stays correct after filtering.
        let pinned_visible = (0..pinned_cols)
            .filter(|&idx| column_is_visible(column_filter, idx))
            .count();
        let mut kept: Vec<(usize, AnyElement, Option<Length>)> = headers_vec
            .into_iter()
            .zip(widths_vec)
            .enumerate()
            .filter(|(idx, _)| column_is_visible(column_filter, *idx))
            .map(|(idx, (h, width))| (idx, h, width))
            .collect();
        let scrollable: Vec<(usize, AnyElement, Option<Length>)> =
            kept.drain(pinned_visible..).collect();

        let pinned_section =
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .children(kept.into_iter().map(|(header_idx, h, width)| {
                    render_header_cell(
                        h,
                        width,
                        header_idx,
                        &shared_element_id,
                        resize_info_ref,
                        use_ui_font,
                        cx,
                    )
                }));

        let inner = div().flex().flex_row().children(scrollable.into_iter().map(
            |(header_idx, h, width)| {
                render_header_cell(
                    h,
                    width,
                    header_idx,
                    &shared_element_id,
                    resize_info_ref,
                    use_ui_font,
                    cx,
                )
            },
        ));
        let mut scrollable_section = div()
            .id("table-header-scrollable")
            .flex_grow_1()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .flex()
            .child(inner);

        if let Some(ref handle) = table_context.h_scroll_handle {
            scrollable_section = scrollable_section.track_scroll(handle);
        }

        outer
            .child(pinned_section)
            .child(scrollable_section)
            .into_any_element()
    } else {
        outer
            .children(
                headers
                    .into_vec()
                    .into_iter()
                    .enumerate()
                    .zip(column_widths.into_vec())
                    .filter(|((idx, _), _)| column_is_visible(column_filter, *idx))
                    .map(|((header_idx, h), width)| {
                        render_header_cell(
                            h.into_any_element(),
                            width,
                            header_idx,
                            &shared_element_id,
                            resize_info_ref,
                            use_ui_font,
                            cx,
                        )
                    }),
            )
            .into_any_element()
    }
}
