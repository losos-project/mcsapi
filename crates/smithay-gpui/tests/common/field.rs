//! A bare text field, for text that arrives through GPUI's input handler.

use std::ops::Range;

use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, ElementInputHandler, EntityInputHandler, FocusHandle, Pixels, Point,
    Render, UTF16Selection, Window, canvas, rgb,
};

/// Red until it holds "hi", then green.
pub struct Field {
    pub focus: FocusHandle,
    pub text: String,
}

impl Render for Field {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (field, focus) = (cx.entity(), self.focus.clone());
        gpui::div()
            .size_full()
            .track_focus(&self.focus)
            .bg(rgb(if self.text == "hi" {
                0x00_ff00
            } else {
                0xff_0000
            }))
            .child(canvas(
                |_, _, _| {},
                move |bounds, (), window, cx: &mut App| {
                    window.handle_input(&focus, ElementInputHandler::new(bounds, field), cx);
                },
            ))
    }
}

impl EntityInputHandler for Field {
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        None
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.text.push_str(text);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        None
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}
