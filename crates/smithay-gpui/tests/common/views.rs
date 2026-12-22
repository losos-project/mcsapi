//! Two small views: one reacts to a click, one to typing.

use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, KeyDownEvent, MouseButton, Point, Render, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};

use super::field::Field;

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

pub fn open_field(cx: &mut App) {
    cx.open_window(options(), |window, cx| -> Entity<Field> {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.new(|_| Field {
            focus,
            text: String::new(),
        })
    })
    .expect("a window opens");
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

/// The swatch, and a menu-like popup under its point (10, 0) that grabs.
pub fn open_with_popup(cx: &mut App) {
    use gpui::popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions};
    use gpui::{WindowKind, point};
    let parent = cx
        .open_window(options(), |_, cx| cx.new(|_| Swatch { clicked: false }))
        .expect("a window opens");
    let popup = PopupOptions {
        parent: parent.into(),
        anchor_rect: Bounds::new(point(px(10.), px(0.)), size(px(1.), px(32.))),
        anchor: PopupAnchor::BottomLeft,
        gravity: PopupGravity::BottomRight,
        constraint_adjustment: PopupConstraintAdjustment::empty(),
        offset: point(px(0.), px(2.)),
        grab: true,
    };
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                Point::default(),
                size(px(40.), px(20.)),
            ))),
            kind: WindowKind::AnchoredPopup(popup),
            ..WindowOptions::default()
        },
        |_, cx| cx.new(|_| Swatch { clicked: false }),
    )
    .expect("a popup opens");
}
