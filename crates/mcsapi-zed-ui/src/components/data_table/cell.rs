//! How one cell of a row or of the header is drawn.

use super::TableRenderContext;
use crate::{
    AnyElement, App, Div, ElementId, FluentBuilder as _, HeaderResizeInfo, InteractiveElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, StyledTypography, div,
};
use gpui::{Length, Stateful};

fn base_cell_style(width: Option<Length>) -> Div {
    div()
        .px_1p5()
        .when_some(width, |this, width| this.w(width))
        .when(width.is_none(), |this| this.flex_1())
        .whitespace_nowrap()
        .text_ellipsis()
        .overflow_hidden()
}

fn base_cell_style_text(width: Option<Length>, use_ui_font: bool, cx: &App) -> Div {
    base_cell_style(width).when(use_ui_font, |el| el.text_ui(cx))
}

pub(super) fn render_cell(
    width: Option<Length>,
    cell: AnyElement,
    ctx: &TableRenderContext,
    cx: &App,
) -> Div {
    if ctx.disable_base_cell_style {
        div()
            .when_some(width, |this, width| this.w(width))
            .when(width.is_none(), |this| this.flex_1())
            .overflow_hidden()
            .child(cell)
    } else {
        base_cell_style_text(width, ctx.use_ui_font, cx)
            .px_1()
            .py_0p5()
            .child(cell)
    }
}

pub(super) fn render_header_cell(
    header: AnyElement,
    width: Option<Length>,
    header_idx: usize,
    shared_element_id: &SharedString,
    resize_info: Option<&HeaderResizeInfo>,
    use_ui_font: bool,
    cx: &App,
) -> Stateful<Div> {
    base_cell_style_text(width, use_ui_font, cx)
        .px_1()
        .py_0p5()
        .child(header)
        .id(ElementId::NamedInteger(
            shared_element_id.clone(),
            header_idx as u64,
        ))
        .when_some(resize_info.cloned(), |this, info| {
            if info.resize_behavior[header_idx].is_resizable() {
                this.on_click(move |event, window, cx| {
                    if event.click_count() > 1 {
                        info.reset_column(header_idx, window, cx);
                    }
                })
            } else {
                this
            }
        })
}
