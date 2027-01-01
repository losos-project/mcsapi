//! What a [`ScrollArea`] does with a wheel, in GPUI's test platform.

#![cfg(feature = "gpui")]

use gpui::{
    Context, IntoElement, Modifiers, Pixels, Point, Render, ScrollDelta, ScrollEvent, ScrollHandle,
    TestAppContext, TouchPhase, VisualTestContext, Window, div, point, prelude::*, px,
};
use mcsapi_components_gpui::ScrollArea;

/// A list in a page, and a row of tabs, each larger than its room.
#[derive(Clone, Default)]
struct Page {
    column: ScrollHandle,
    list: ScrollHandle,
    tabs: ScrollHandle,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let block = |w: f32, h: f32| div().flex_none().w(px(w)).h(px(h));
        div()
            .size(px(200.0))
            .flex()
            .flex_col()
            .child(
                ScrollArea::across("tabs")
                    .track(&self.tabs)
                    .child(block(500.0, 40.0)),
            )
            .child(
                ScrollArea::down("page")
                    .track(&self.column)
                    .child(
                        ScrollArea::down("list")
                            .track(&self.list)
                            .up_to(100.0)
                            .child(block(150.0, 150.0)),
                    )
                    .child(block(150.0, 400.0)),
            )
    }
}

impl Page {
    fn shown(cx: &mut TestAppContext) -> (Self, &mut VisualTestContext) {
        let page = Self::default();
        let (_, cx) = cx.add_window_view(|_, _| page.clone());
        cx.run_until_parked();
        (page, cx)
    }

    fn wheel(cx: &mut VisualTestContext, position: Point<Pixels>, down: f32) {
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.0), px(-down))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_plain_wheel_moves_a_row_sideways(cx: &mut TestAppContext) {
    let (page, cx) = Page::shown(cx);
    Page::wheel(cx, point(px(50.0), px(20.0)), 60.0);
    assert_eq!(page.tabs.offset().x, px(-60.0));
    Page::wheel(cx, point(px(50.0), px(20.0)), 1000.0);
    assert_eq!(page.tabs.offset().x, px(-300.0), "stops at the last tab");
}

#[gpui::test]
fn a_list_keeps_the_wheel_until_its_end(cx: &mut TestAppContext) {
    let (page, cx) = Page::shown(cx);
    let on_list = point(px(50.0), px(80.0));
    Page::wheel(cx, on_list, 30.0);
    assert_eq!(
        (page.list.offset().y, page.column.offset().y),
        (px(-30.0), px(0.0))
    );
    Page::wheel(cx, on_list, 40.0);
    assert_eq!(
        (page.list.offset().y, page.column.offset().y),
        (px(-50.0), px(0.0))
    );
    Page::wheel(cx, on_list, 20.0);
    assert_eq!(
        (page.list.offset().y, page.column.offset().y),
        (px(-50.0), px(-20.0))
    );
}

#[gpui::test]
fn the_bar_can_be_dragged(cx: &mut TestAppContext) {
    let (page, cx) = Page::shown(cx);
    // The thumb runs down the page's right edge, from under the tabs.
    let thumb = point(px(193.0), px(60.0));
    cx.simulate_mouse_down(thumb, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        point(px(193.0), px(250.0)),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        point(px(193.0), px(250.0)),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert_eq!(page.column.offset().y, -page.column.max_offset().y);
}
