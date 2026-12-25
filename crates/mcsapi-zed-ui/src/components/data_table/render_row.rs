//! How one row is drawn.

use super::{
    TableRenderContext,
    cell::render_cell,
    render_context::{column_is_visible, is_pinned_layout},
};
use crate::{
    ActiveTheme as _, AnyElement, App, FluentBuilder as _, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
    table_row::{IntoTableRow as _, TableRow},
};
use gpui::{DefiniteLength, Length, transparent_black};

pub fn render_table_row(
    row_index: usize,
    items: TableRow<impl IntoElement>,
    table_context: TableRenderContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let is_striped = table_context.row_look.striped;
    let is_last = row_index == table_context.total_row_count - 1;
    let bg = if row_index % 2 == 1 && is_striped {
        Some(cx.theme().colors().text.opacity(0.05))
    } else {
        None
    };
    let cols = items.cols();
    let column_widths = match &table_context.column_widths {
        Some(widths) => widths.clone().map(Some),
        None => vec![None; cols].into_table_row(cols),
    };
    let mut row = div()
        // NOTE: `h_flex()` sneakily applies `items_center()` which is not default behavior for div element.
        // Applying `.flex().flex_row()` manually to overcome that
        .flex()
        .flex_row()
        .id(("table_row", row_index))
        .size_full()
        .when_some(bg, gpui::Styled::bg)
        .when(table_context.row_look.show_hover, |row| {
            row.hover(|s| s.bg(cx.theme().colors().element_hover.opacity(0.6)))
        });

    let pinned_cols = table_context.pinned_cols;
    let column_filter = table_context.column_filter.as_ref();

    // Only `Resizable` columns (independent absolute pixel widths) should leave the wrapper
    // hugging their combined width so the row border stops at the last column. Percentage
    // widths (`Redistributable`) need a full-size ancestor for their fractions to resolve
    // against, and `flex_1`/auto cells are meant to stretch across the whole row anyway.
    let is_absolute_width_table = table_context.column_widths.as_ref().is_some_and(|widths| {
        widths
            .as_slice()
            .iter()
            .all(|width| matches!(width, Length::Definite(DefiniteLength::Absolute(_))))
    });

    let cell_iter = items
        .into_vec()
        .into_iter()
        .map(IntoElement::into_any_element)
        .zip(column_widths.into_vec())
        .enumerate()
        .filter(|(idx, _)| column_is_visible(column_filter, *idx))
        .map(|(_, pair)| pair);

    let render_section = |cells: Box<dyn Iterator<Item = (AnyElement, Option<Length>)>>| {
        div()
            .flex()
            .flex_row()
            .when(!is_striped && table_context.row_look.show_borders, |row| {
                row.border_b_1().map(|row| {
                    if is_last {
                        row.border_color(transparent_black())
                    } else {
                        row.border_color(cx.theme().colors().border)
                    }
                })
            })
            .children(cells.map(|(cell, width)| render_cell(width, cell, &table_context, cx)))
    };

    if is_pinned_layout(pinned_cols, cols) && is_absolute_width_table {
        // Drop filtered columns before splitting into pinned/scrollable sections. The number of
        // pinned columns that survive filtering determines where the kept cells are split.
        let pinned_visible = (0..pinned_cols)
            .filter(|&idx| column_is_visible(column_filter, idx))
            .count();

        let mut cells: Vec<_> = cell_iter.collect();
        let scrollable_cells = cells.split_off(pinned_visible);

        // Scrollable section: overflow_x_scroll + track_scroll so GPUI handles the visual
        // shift natively without requiring per-scroll re-renders of list items.
        // restrict_scroll_to_axis lets vertical scroll events pass through to the list.
        let mut scrollable_section = div()
            .id(("table-row-scrollable", row_index as u64))
            .flex_grow_1()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .flex()
            .child(render_section(Box::new(scrollable_cells.into_iter())));

        if let Some(ref handle) = table_context.h_scroll_handle {
            scrollable_section = scrollable_section.track_scroll(handle);
        }

        let pinned_section = render_section(Box::new(cells.into_iter())).flex_shrink_0();

        row = row.child(pinned_section).child(scrollable_section);
    } else {
        row = row.child(
            render_section(Box::new(cell_iter))
                .when(!is_absolute_width_table, gpui::Styled::size_full),
        );
    }

    let row = if let Some(map_row) = table_context.map_row {
        map_row((row_index, row), window, cx)
    } else {
        row.into_any_element()
    };

    div().size_full().child(row).into_any_element()
}
