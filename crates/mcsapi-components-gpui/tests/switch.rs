//! The switch, in GPUI's test platform.

#![cfg(feature = "gpui")]

use std::{cell::Cell, rc::Rc};

use gpui::{
    Context, IntoElement, KeyUpEvent, Keystroke, Pixels, Render, TestAppContext, VisualTestContext,
    Window, div, prelude::*, px,
};
use mcsapi_components_gpui::Switch;

/// A switch over one that is off limits, in a column of `width`.
struct Page {
    width: Pixels,
    told: Rc<Cell<Option<bool>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let told = self.told.clone();
        let row = |name: &'static str| div().flex().debug_selector(move || name.into());
        div()
            .flex()
            .flex_col()
            .w(self.width)
            .child(row("FIRST").child(Switch::new("off-limits", false).label("No").enabled(false)))
            .child(
                row("SECOND").child(
                    Switch::new("copies", false)
                        .label("Keep a copy of every file on this computer on the other one")
                        .on_change(move |on, _, _| told.set(Some(*on))),
                ),
            )
    }
}

impl Page {
    fn open(
        width: f32,
        cx: &mut TestAppContext,
    ) -> (Rc<Cell<Option<bool>>>, &mut VisualTestContext) {
        let told = Rc::new(Cell::new(None));
        let (_, cx) = cx.add_window_view({
            let told = told.clone();
            move |_, _| Self {
                width: px(width),
                told,
            }
        });
        cx.run_until_parked();
        (told, cx)
    }
}

#[gpui::test]
fn tab_reaches_it_and_space_turns_it_on(cx: &mut TestAppContext) {
    let (told, cx) = Page::open(600.0, cx);
    cx.update(gpui::Window::focus_next);
    cx.run_until_parked();
    // GPUI clicks what has the focus once the key is let go.
    cx.simulate_keystrokes("space");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("space").expect("a key"),
    });
    assert_eq!(told.get(), Some(true), "past the one that is off limits");
}

#[gpui::test]
fn a_long_label_wraps(cx: &mut TestAppContext) {
    let (_, cx) = Page::open(160.0, cx);
    let short = cx.debug_bounds("FIRST").expect("the first row");
    let long = cx.debug_bounds("SECOND").expect("the second row");
    assert!(long.size.height > short.size.height * 2.0);
    assert!(long.size.width <= px(160.0));
}

#[gpui::test]
fn it_stands_at_the_end_of_its_row(cx: &mut TestAppContext) {
    let (told, cx) = Page::open(600.0, cx);
    let row = cx.debug_bounds("SECOND").expect("the second row");
    let end = gpui::point(row.right() - px(12.0), row.center().y);
    cx.simulate_click(end, gpui::Modifiers::none());
    assert_eq!(told.get(), Some(true));
}
