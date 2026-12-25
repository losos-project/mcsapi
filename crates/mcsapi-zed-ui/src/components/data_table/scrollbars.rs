//! The scrollbars of a table that can be interacted with.

use super::{ColumnWidthConfig, TableInteractionState};
use crate::{
    AnyElement, App, Div, InteractiveElement, IntoElement, ParentElement, ScrollAxes, Scrollbars,
    StatefulInteractiveElement, Styled, Window, WithScrollbar, div,
};
use gpui::{Entity, ListState};

/// Wraps `table` so that it scrolls, takes the focus and shows its scrollbars.
pub(super) fn render_with_scrollbars(
    table: Div,
    state: &Entity<TableInteractionState>,
    column_width_config: ColumnWidthConfig,
    variable_list_state: Option<ListState>,
    is_resizable: bool,
    uses_pinned_layout: bool,
    pinned_cols: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let content = if is_resizable && !uses_pinned_layout {
        let h_scroll_container = div()
            .id("table-h-scroll")
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .flex_grow_1()
            .h_full()
            .track_scroll(&state.read(cx).horizontal_scroll_handle)
            .child(table);
        div().size_full().child(h_scroll_container)
    } else {
        table
    };

    // Attach vertical scrollbars (converts Div → Stateful<Div>)
    let scrollbars = state
        .read(cx)
        .custom_scrollbar
        .clone()
        .unwrap_or_else(|| Scrollbars::new(ScrollAxes::Both));
    let mut content = if let Some(list_state) = variable_list_state {
        content.custom_scrollbars(scrollbars.tracked_scroll_handle(&list_state), window, cx)
    } else {
        content.custom_scrollbars(
            scrollbars.tracked_scroll_handle(&state.read(cx).scroll_handle),
            window,
            cx,
        )
    };

    // Works for both modes since they share horizontal_scroll_handle.
    if is_resizable {
        if let ColumnWidthConfig::Resizable(rc_state) = column_width_config {
            let pinned_width = rc_state
                .read(cx)
                .pinned_width(pinned_cols, window.rem_size());
            // With pinned columns the scrollbar should only span the scrollable area.
            // An absolute overlay inset on all sides then overriding left to pinned_width
            // gives the correct bounds (full height via top+bottom, correct width via
            // right+left) without needing to hardcode the scrollbar thickness.
            let h_scrollbar = div().absolute().inset_0().left(pinned_width);
            let h_scrollbar = h_scrollbar.custom_scrollbars(
                Scrollbars::new(ScrollAxes::Horizontal)
                    .tracked_scroll_handle(&state.read(cx).horizontal_scroll_handle),
                window,
                cx,
            );
            content = content.child(h_scrollbar);
        } else {
            content = content.custom_scrollbars(
                Scrollbars::new(ScrollAxes::Horizontal)
                    .tracked_scroll_handle(&state.read(cx).horizontal_scroll_handle),
                window,
                cx,
            );
        }
    }

    content
        .restrict_scroll_to_axis()
        .track_focus(&state.read(cx).focus_handle)
        .id(("table", state.entity_id()))
        .into_any_element()
}
