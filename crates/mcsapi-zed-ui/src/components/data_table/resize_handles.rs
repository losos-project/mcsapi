//! The handles between columns that have their own widths.

use super::ResizableColumnsState;
use crate::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, Pixels, RESIZE_DIVIDER_WIDTH,
    StatefulInteractiveElement, Styled, TableResizeBehavior, Window, div, px,
    render_column_resize_divider, table_row::TableRow,
};
use gpui::{AbsoluteLength, Entity, ScrollHandle};
use std::{ops::Range, rc::Rc};

/// Builds resize dividers for the given column range, positioned absolutely from `left: 0`.
/// When `interactive` is false, dividers render as plain visual lines with no drag/click handlers.
fn build_resize_dividers(
    columns_state: &Entity<ResizableColumnsState>,
    widths: &TableRow<AbsoluteLength>,
    resize_behavior: &TableRow<TableResizeBehavior>,
    range: Range<usize>,
    interactive: bool,
    rem_size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let entity_id = columns_state.entity_id();
    let last = range.end.saturating_sub(1);
    let mut dividers = Vec::with_capacity(range.end - range.start);
    let mut accumulated = px(0.);

    for col_idx in range {
        accumulated = accumulated + widths[col_idx].to_pixels(rem_size);

        // Add a resize divider after every column, including the last.
        // For the last column the divider is pulled 1px inward so it isn't clipped
        // by the overflow_hidden content container.
        let divider_left = if col_idx == last {
            accumulated - px(RESIZE_DIVIDER_WIDTH)
        } else {
            accumulated
        };
        let divider = div().id(col_idx).absolute().top_0().left(divider_left);
        let on_reset: Rc<dyn Fn(&mut Window, &mut App)> = {
            let columns_state = columns_state.clone();
            Rc::new(move |_window, cx| {
                columns_state.update(cx, |state, cx| {
                    state.reset_column_to_initial_width(col_idx);
                    cx.notify();
                });
            })
        };
        let is_resizable = interactive && resize_behavior[col_idx].is_resizable();
        dividers.push(render_column_resize_divider(
            divider,
            col_idx,
            is_resizable,
            entity_id,
            on_reset,
            None,
            window,
            cx,
        ));
    }
    dividers
}

pub(super) fn render_resize_handles_resizable(
    columns_state: &Entity<ResizableColumnsState>,
    pinned_cols: usize,
    h_scroll_handle: Option<&ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = columns_state.read(cx);
    let widths = state.widths.clone();
    let resize_behavior = state.resize_behavior().clone();

    let rem_size = window.rem_size();
    let n_cols = widths.cols();
    let pinned_cols = pinned_cols.min(n_cols);

    if pinned_cols == 0 {
        let dividers = build_resize_dividers(
            columns_state,
            &widths,
            &resize_behavior,
            0..n_cols,
            true,
            rem_size,
            window,
            cx,
        );
        return div()
            .id("resize-handles")
            .absolute()
            .inset_0()
            .w_full()
            .children(dividers)
            .into_any_element();
    }

    let pinned_width = state.pinned_width(pinned_cols, rem_size);
    let total_scrollable_width = state.scrollable_width(pinned_cols, rem_size);

    // Non-interactive: pinned columns don't visually shift with scroll, so resizing them would
    // need separate drag-math from the scrollable columns. Header double-click reset still works.
    let pinned_dividers = build_resize_dividers(
        columns_state,
        &widths,
        &resize_behavior,
        0..pinned_cols,
        false,
        rem_size,
        window,
        cx,
    );
    let pinned_overlay = div()
        .id("resize-handles-pinned")
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(pinned_width)
        .children(pinned_dividers);

    let scrollable_dividers = build_resize_dividers(
        columns_state,
        &widths,
        &resize_behavior,
        pinned_cols..n_cols,
        true,
        rem_size,
        window,
        cx,
    );

    // Sized inner div gives the overflow container something to scroll against.
    let inner = div()
        .relative()
        .w(total_scrollable_width)
        .h_full()
        .children(scrollable_dividers);

    let mut overlay = div()
        .id("resize-handles")
        .absolute()
        .top_0()
        .bottom_0()
        .left(pinned_width)
        .right_0()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .child(inner);

    if let Some(handle) = h_scroll_handle {
        overlay = overlay.track_scroll(handle);
    }

    div()
        .id("resize-handles-wrapper")
        .absolute()
        .inset_0()
        .child(pinned_overlay)
        .child(overlay)
        .into_any_element()
}
