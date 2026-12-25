//! The download progress in the tooltip of the button.

use super::UpdateButton;
use crate::prelude::*;
use gpui::{TestAppContext, point};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

struct TestTooltip {
    rendered: Rc<Cell<u32>>,
}

impl Render for TestTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.rendered.set(self.rendered.get() + 1);
        div().child("tooltip")
    }
}

struct PreviewLikeButtons {
    tooltip_built: Rc<Cell<bool>>,
    tooltip_rendered: Rc<Cell<u32>>,
}

impl Render for PreviewLikeButtons {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let tooltip_built = self.tooltip_built.clone();
        let tooltip_rendered = self.tooltip_rendered.clone();
        crate::v_flex()
            .size_full()
            .child(UpdateButton::checking())
            .child(
                UpdateButton::downloading(Some(0.5)).tooltip_fn(move |_, cx| {
                    tooltip_built.set(true);
                    let rendered = tooltip_rendered.clone();
                    cx.new(|_| TestTooltip { rendered }).into()
                }),
            )
            .child(UpdateButton::updated("Update to Version: 1.0.0"))
    }
}

#[gpui::test]
async fn test_downloading_tooltip_shows_in_preview_like_layout(cx: &mut TestAppContext) {
    cx.update(|cx| {
        theme::init(theme::LoadThemes::JustBase, cx);
    });
    let tooltip_built = Rc::new(Cell::new(false));
    let tooltip_rendered = Rc::new(Cell::new(0));
    let (_view, cx) = cx.add_window_view({
        let tooltip_built = tooltip_built.clone();
        let tooltip_rendered = tooltip_rendered.clone();
        |_, _| PreviewLikeButtons {
            tooltip_built,
            tooltip_rendered,
        }
    });

    cx.simulate_mouse_move(point(px(30.), px(30.)), None, gpui::Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(point(px(31.), px(30.)), None, gpui::Modifiers::default());
    cx.run_until_parked();

    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();

    assert!(tooltip_built.get(), "tooltip should have been built");

    tooltip_rendered.set(0);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(
        tooltip_rendered.get() > 0,
        "tooltip should still be rendered after another frame"
    );
}
