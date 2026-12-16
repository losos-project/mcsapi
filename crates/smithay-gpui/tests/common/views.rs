//! Two small views: one reacts to a click, one to typing.

use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, KeyDownEvent, MouseButton, Point, Render, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};

/// Red until it is clicked, then green.
pub struct Swatch {
    pub clicked: bool,
}

impl Render for Swatch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(if self.clicked { 0x00_ff00 } else { 0xff_0000 }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.clicked = true;
                    cx.notify();
                }),
            )
    }
}

/// Red until "hi" has been typed into it, then green.
pub struct Typed {
    pub focus: FocusHandle,
    pub text: String,
}

impl Render for Typed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .track_focus(&self.focus)
            .bg(rgb(if self.text == "hi" {
                0x00_ff00
            } else {
                0xff_0000
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.text.extend(event.keystroke.key_char.as_deref());
                cx.notify();
            }))
    }
}

fn options() -> WindowOptions {
    let bounds = Bounds::new(Point::default(), size(px(64.), px(32.)));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..WindowOptions::default()
    }
}

pub fn open_swatch(cx: &mut App) {
    cx.open_window(options(), |_, cx| cx.new(|_| Swatch { clicked: false }))
        .expect("a window opens");
}

pub fn open_typed(cx: &mut App) {
    cx.open_window(options(), |window, cx| -> Entity<Typed> {
        let view = cx.new(|cx| Typed {
            focus: cx.focus_handle(),
            text: String::new(),
        });
        window.focus(&view.read(cx).focus.clone(), cx);
        view
    })
    .expect("a window opens");
}
