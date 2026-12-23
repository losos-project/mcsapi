//! Windows open, draw, and answer input without a display server.
#![cfg(feature = "gpui")]

mod common;

use common::views::{
    open_field, open_growing, open_swatch, open_tinted, open_typed, open_with_popup,
};
use common::{Compositor, key, pixel};
use gpui::{ClipboardItem, accesskit::Role};
use smithay_gpui::{Event, Input, Request};

#[test]
fn a_window_is_drawn_offscreen() {
    let compositor = Compositor::start(open_swatch);
    compositor.window();
    let frame = compositor.frame();
    assert_eq!((frame.width, frame.height), (64, 32));
    assert_eq!(pixel(&frame, 32, 16), [255, 0, 0, 255]);
}

#[test]
fn a_transparent_window_keeps_its_transparency() {
    let compositor = Compositor::start(open_tinted);
    compositor.window();
    let frame = compositor.frame();
    assert_eq!(pixel(&frame, 32, 8), [0, 0, 0, 0]);
    let [red, green, blue, alpha] = pixel(&frame, 32, 24);
    assert_eq!((green, blue), (0, 0));
    assert!(red.abs_diff(128) <= 1 && alpha.abs_diff(128) <= 1);
}

#[test]
fn a_click_reaches_the_view() {
    let compositor = Compositor::start(open_swatch);
    let window = compositor.window();
    compositor.frame();
    compositor.click(window);
    assert_eq!(pixel(&compositor.frame(), 32, 16), [0, 255, 0, 255]);
}

#[test]
fn typing_reaches_the_focused_view() {
    let compositor = Compositor::start(open_typed);
    let window = compositor.window();
    compositor.frame();
    compositor.input(window, [key("h")]);
    assert_eq!(pixel(&compositor.frame(), 32, 16), [255, 0, 0, 255]);
    compositor.input(window, [key("i")]);
    assert_eq!(pixel(&compositor.frame(), 32, 16), [0, 255, 0, 255]);
}

#[test]
fn a_focused_field_takes_typed_and_pasted_text() {
    let compositor = Compositor::start(open_field);
    let window = compositor.window();
    compositor.frame();
    compositor.input(window, [key("h")]);
    assert_eq!(pixel(&compositor.frame(), 32, 16), [255, 0, 0, 255]);
    compositor.input(window, [Input::Text("i".to_owned())]);
    assert_eq!(pixel(&compositor.frame(), 32, 16), [0, 255, 0, 255]);
}

#[test]
fn the_compositor_is_told_what_is_in_a_window_when_that_changes() {
    let compositor = Compositor::start(open_swatch);
    let window = compositor.window();
    let told = || loop {
        match compositor.next() {
            Event::FrameWanted(_) => compositor.runtime.send(Request::Tick),
            Event::Access { tree, window: of } if tree.nodes.len() > 1 => {
                assert_eq!(of, window);
                let swatch = tree
                    .nodes
                    .iter()
                    .find(|(_, node)| node.label() == Some("Swatch"));
                break swatch.expect("the view has a name").1.clone();
            }
            _ => {}
        }
    };
    let swatch = told();
    assert_eq!(swatch.role(), Role::Button);
    assert_eq!(swatch.bounds().map(|b| (b.x1, b.y1)), Some((64.0, 32.0)));
    assert_eq!(swatch.is_selected(), Some(false));
    compositor.click(window);
    assert_eq!(told().is_selected(), Some(true));
}

#[test]
fn what_the_app_copies_reaches_the_compositor_and_can_be_read_back() {
    let compositor = Compositor::start(|cx| {
        cx.write_to_clipboard(ClipboardItem::new_string("milk".to_owned()));
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        cx.write_to_clipboard(ClipboardItem::new_string(format!("{copied:?}")));
    });
    assert_eq!(compositor.next(), Event::Copied("milk".to_owned()));
    assert_eq!(
        compositor.next(),
        Event::Copied("Some(\"milk\")".to_owned())
    );
}

#[test]
fn a_resize_redraws_at_the_new_size_and_scale() {
    let compositor = Compositor::start(open_swatch);
    let window = compositor.window();
    compositor.frame();
    compositor.runtime.send(Request::Resize {
        window,
        width: 40.0,
        height: 20.0,
        scale: 2.0,
    });
    let frame = compositor.frame();
    assert_eq!((frame.width, frame.height), (80, 40));
    assert!((frame.scale - 2.0).abs() < f32::EPSILON);
    assert_eq!(pixel(&frame, 40, 20), [255, 0, 0, 255]);
}

#[test]
fn an_app_may_resize_its_window_while_it_draws() {
    let compositor = Compositor::start(open_growing);
    compositor.window();
    let grown = loop {
        let frame = compositor.frame();
        if pixel(&frame, 32, 16) == [0, 255, 0, 255] {
            break frame;
        }
    };
    assert_eq!((grown.width, grown.height), (80, 48));
}

#[test]
fn closing_a_window_tells_the_compositor() {
    let compositor = Compositor::start(open_swatch);
    let window = compositor.window();
    compositor.frame();
    compositor.runtime.send(Request::Close(window));
    loop {
        if compositor.next() == Event::Closed(window) {
            break;
        }
    }
}

#[test]
fn dropping_the_runtime_ends_the_app() {
    let compositor = Compositor::start(open_swatch);
    compositor.window();
    drop(compositor);
}

#[test]
fn a_popup_says_where_it_hangs() {
    let compositor = Compositor::start(open_with_popup);
    let mut windows = Vec::new();
    while windows.len() < 2 {
        if let Event::Opened { window, popup, .. } = compositor.next() {
            windows.push((window, popup));
        }
    }
    let (parent, none) = windows[0];
    assert_eq!(none, None);
    let popup = windows[1].1.expect("the second window is a popup");
    assert_eq!(popup.parent, parent);
    assert_eq!((popup.x, popup.y), (10.0, 34.0));
    assert!(popup.grab);
}
