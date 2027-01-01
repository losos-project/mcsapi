//! What folds, in GPUI's test platform.

#![cfg(feature = "gpui")]

use gpui::{
    Context, IntoElement, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use mcsapi_components_gpui::Collapsible;

/// A plain one, one whose header is an element, and one the page holds.
#[derive(Default)]
struct Page {
    /// Whether the last one is open, and how often a press asked for it.
    held: (bool, usize),
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let box_named = |name: &'static str| div().h(px(20.0)).debug_selector(move || name.into());
        div()
            .flex()
            .flex_col()
            .w(px(300.0))
            .child(
                Collapsible::new("files", "Files")
                    .divided()
                    .detail("3 on")
                    .child(box_named("FIRST")),
            )
            .child(
                Collapsible::new("headphones", "Headphones")
                    .header(box_named("HEADER").w_full())
                    .child(box_named("SECOND")),
            )
            .child(
                Collapsible::new("held", "Held")
                    .header(box_named("HOLDER").w_full())
                    .held(
                        self.held.0,
                        cx.listener(|this, open: &bool, _, cx| {
                            // The first press is turned down.
                            this.held = (*open && this.held.1 > 0, this.held.1 + 1);
                            cx.notify();
                        }),
                    )
                    .child(box_named("THIRD")),
            )
    }
}

impl Page {
    fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
        let (_, cx) = cx.add_window_view(|_, _| Self::default());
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

#[gpui::test]
fn the_app_may_hold_it(cx: &mut TestAppContext) {
    let cx = Page::open(cx);
    let header = cx.debug_bounds("HOLDER").expect("the header");
    cx.simulate_click(header.center(), Modifiers::default());
    assert!(!Page::shows("THIRD", cx), "the page said no");
    cx.simulate_click(header.center(), Modifiers::default());
    assert!(Page::shows("THIRD", cx));
    cx.simulate_click(header.center(), Modifiers::default());
    assert!(!Page::shows("THIRD", cx));
}
