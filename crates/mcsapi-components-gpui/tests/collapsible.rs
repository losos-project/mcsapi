//! What folds, in GPUI's test platform.

#![cfg(feature = "gpui")]

use gpui::{
    Context, IntoElement, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use mcsapi_components_gpui::{Collapsible, accordion_item};

/// A plain one over one whose header is an element.
struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let box_named = |name: &'static str| div().h(px(20.0)).debug_selector(move || name.into());
        div()
            .flex()
            .flex_col()
            .w(px(300.0))
            .child(
                accordion_item("files", "Files")
                    .detail("3 on")
                    .child(box_named("FIRST")),
            )
            .child(
                Collapsible::new("headphones", "Headphones")
                    .header(box_named("HEADER").w_full())
                    .child(box_named("SECOND")),
            )
    }
}

impl Page {
    fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
        let (_, cx) = cx.add_window_view(|_, _| Self);
        cx.run_until_parked();
        cx
    }

    fn shows(name: &'static str, cx: &mut VisualTestContext) -> bool {
        cx.run_until_parked();
        cx.debug_bounds(name).is_some()
    }
}

#[gpui::test]
fn the_arrow_keys_open_and_fold_it(cx: &mut TestAppContext) {
    let cx = Page::open(cx);
    assert!(!Page::shows("FIRST", cx), "it starts folded");
    cx.update(Window::focus_next);
    cx.simulate_keystrokes("left");
    assert!(!Page::shows("FIRST", cx), "folded already");
    cx.simulate_keystrokes("right");
    assert!(Page::shows("FIRST", cx));
    cx.simulate_keystrokes("right");
    assert!(Page::shows("FIRST", cx), "open already");
    cx.simulate_keystrokes("left");
    assert!(!Page::shows("FIRST", cx));
}

#[gpui::test]
fn tab_reaches_each_and_space_turns_it_over(cx: &mut TestAppContext) {
    let cx = Page::open(cx);
    cx.update(Window::focus_next);
    cx.update(Window::focus_next);
    cx.simulate_keystrokes("space");
    // GPUI clicks what has the focus once the key is let go.
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("space").expect("a key"),
    });
    assert!(Page::shows("SECOND", cx));
    assert!(!Page::shows("FIRST", cx), "each folds by itself");
}

#[gpui::test]
fn a_click_anywhere_on_its_header_opens_it(cx: &mut TestAppContext) {
    let cx = Page::open(cx);
    let header = cx.debug_bounds("HEADER").expect("the header");
    cx.simulate_click(header.center(), Modifiers::default());
    assert!(Page::shows("SECOND", cx));
    cx.simulate_click(header.center(), Modifiers::default());
    assert!(!Page::shows("SECOND", cx));
}
