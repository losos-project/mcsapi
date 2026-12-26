//! Draws the dividers between columns, with the handles that resize them.

use crate::handlers::SharedWindowHandler;
use std::rc::Rc;

use gpui::{AppContext as _, Empty, Entity, EntityId, Length, Stateful};

use super::{
    DraggedColumn, RESIZE_COLUMN_WIDTH, RESIZE_DIVIDER_WIDTH, RedistributableColumnsState,
    is_column_hidden, redistribute_hidden_widths,
};
use crate::{
    ActiveTheme as _, AnyElement, App, Div, FluentBuilder as _, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window,
    components::data_table::table_row::TableRow, div, h_flex, px,
};

pub fn render_redistributable_columns_resize_handles(
    columns_state: &Entity<RedistributableColumnsState>,
    hidden: Option<&TableRow<bool>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (column_widths, resize_behavior) = {
        let state = columns_state.read(cx);
        (
            redistribute_hidden_widths(&state.widths_to_render(), hidden),
            state.resize_behavior().clone(),
        )
    };

    // Only the visible columns participate in the layout; filtered columns are skipped entirely
    // (no spacer, no divider) so we don't draw a stray resize line where a hidden column was.
    let visible_cols: Vec<usize> = (0..column_widths.cols())
        .filter(|idx| !is_column_hidden(hidden, *idx))
        .collect();

    let mut children: Vec<AnyElement> = Vec::with_capacity(visible_cols.len() * 2);
    for (position, &col_idx) in visible_cols.iter().enumerate() {
        children.push(resize_spacer(column_widths[col_idx]).into_any_element());

        // A divider is rendered after every visible column except the last, mirroring the
        // original `intersperse` behavior but in terms of visible columns.
        let is_last_visible = position + 1 == visible_cols.len();
        if is_last_visible {
            continue;
        }

        let columns_state = columns_state.clone();
        let on_reset = {
            let columns_state = columns_state.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                columns_state.update(cx, |columns, cx| {
                    columns.reset_column_to_initial_width(col_idx, window);
                    cx.notify();
                });
            })
        };
        let divider = ColumnDivider {
            line: div().id(col_idx).relative().top_0(),
            col_idx,
            is_resizable: resize_behavior[col_idx].is_resizable(),
            state_id: columns_state.entity_id(),
            on_reset,
            on_drag_end: Some(Box::new(move |cx| {
                columns_state.update(cx, |state, _| state.commit_preview());
            })),
        };
        children.push(divider.render(window, cx));
    }

    h_flex()
        .id("resize-handles")
        .absolute()
        .inset_0()
        .w_full()
        .children(children)
        .into_any_element()
}

/// Runs when the person lets go of a handle.
type DragEndHandler = Box<dyn Fn(&mut App)>;

/// The line after a column, with the handle that resizes the column.
pub(crate) struct ColumnDivider {
    /// The line itself, which already is where it belongs.
    pub(crate) line: Stateful<Div>,
    pub(crate) col_idx: usize,
    pub(crate) is_resizable: bool,
    /// The owner of the columns, which a drag names.
    pub(crate) state_id: EntityId,
    /// Runs on a double click, to give the column its first width back.
    pub(crate) on_reset: SharedWindowHandler,
    /// Runs when a drag ends, to keep the widths that it showed.
    pub(crate) on_drag_end: Option<DragEndHandler>,
}

impl ColumnDivider {
    pub(crate) fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self {
            line,
            col_idx,
            is_resizable,
            state_id,
            on_reset,
            on_drag_end,
        } = self;

        window.with_id(col_idx, |window| {
            let mut resize_divider = line.w(px(RESIZE_DIVIDER_WIDTH)).h_full().bg(cx
                .theme()
                .colors()
                .border
                .opacity(0.8));

            let mut resize_handle = div()
                .id("column-resize-handle")
                .absolute()
                .left_neg_0p5()
                .w(px(RESIZE_COLUMN_WIDTH))
                .h_full();

            if is_resizable {
                let is_highlighted = window.use_state(cx, |_window, _cx| false);

                resize_divider = resize_divider.when(*is_highlighted.read(cx), |div| {
                    div.bg(cx.theme().colors().border_focused)
                });

                resize_handle = resize_handle
                    .on_hover({
                        let is_highlighted = is_highlighted.clone();
                        move |&was_hovered, _, cx| is_highlighted.write(cx, was_hovered)
                    })
                    .cursor_col_resize()
                    .on_click(move |event, window, cx| {
                        if event.click_count() >= 2 {
                            on_reset(window, cx);
                        }
                        cx.stop_propagation();
                    })
                    .on_drag(DraggedColumn { col_idx, state_id }, {
                        let is_highlighted = is_highlighted.clone();
                        move |_, _offset, _window, cx| {
                            is_highlighted.write(cx, true);
                            cx.new(|_cx| Empty)
                        }
                    })
                    .on_drop::<DraggedColumn>(move |_, _, cx| {
                        is_highlighted.write(cx, false);
                        if let Some(on_drag_end) = &on_drag_end {
                            on_drag_end(cx);
                        }
                    });
            }

            resize_divider.child(resize_handle).into_any_element()
        })
    }
}

fn resize_spacer(width: Length) -> Div {
    div().w(width).h_full()
}
