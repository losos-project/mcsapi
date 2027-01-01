//! The bar, as a GPUI view.

use mcsapi_compositor::smithay_gpui::gpui::prelude::*;
use mcsapi_compositor::smithay_gpui::gpui::{
    App, Bounds, Context, MouseButton as GpuiButton, Point, Render, Window, WindowBounds,
    WindowOptions, div, px, rgb, size,
};

/// What the bar shows: a label and a counter that its own click handler moves.
pub struct Bar {
    clicks: usize,
}

impl Bar {
    /// How tall the bar is, in logical pixels.
    pub fn height() -> f32 {
        32.0
    }

    /// The same, in whole pixels.
    pub fn height_px() -> i32 {
        32
    }
}

impl Render for Bar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .bg(rgb(0x001b_1b1f))
            .text_color(rgb(0x00e6_e6ea))
            .font_family("Slop Sans")
            .text_size(px(14.))
            .child("mcsapi · drawn by GPUI inside the compositor")
            .child(
                div()
                    .id("count")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x0033_3340))
                    .hover(|style| style.bg(rgb(0x0044_4455)))
                    .cursor_pointer()
                    .child(format!("clicked {} times", self.clicks))
                    .on_mouse_down(
                        GpuiButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.clicks += 1;
                            cx.notify();
                        }),
                    ),
            )
    }
}

pub fn open_bar(cx: &mut App) {
    let bounds = Bounds::new(Point::default(), size(px(1280.), px(Bar::height())));
    let window = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        },
        |_, cx| cx.new(|_| Bar { clicks: 0 }),
    );
    cx.spawn(async move |_| {
        window.await.expect("the bar opens");
    })
    .detach();
}
