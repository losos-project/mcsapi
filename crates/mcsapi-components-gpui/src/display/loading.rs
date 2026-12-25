//! Loading states: placeholders, a spinner and a progress bar.

use std::{
    sync::OnceLock,
    time::{Duration, Instant},
};

use gpui::{
    Animation, AnimationExt as _, App, Bounds, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, px,
};

use crate::Tokens;

/// shadcn's Skeleton: a pulsing placeholder for content that is loading.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Skeleton {
    width: f32,
    height: f32,
    circle: bool,
}

impl Skeleton {
    /// A rounded rectangle `width` by `height`.
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            circle: false,
        }
    }

    /// A circle `diameter` across.
    pub fn circle(diameter: f32) -> Self {
        Self {
            width: diameter,
            height: diameter,
            circle: true,
        }
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let shape = div()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .bg(t.muted);
        let shape = if self.circle {
            shape.rounded_full()
        } else {
            shape.rounded(t.radius)
        };
        let id = SharedString::from(format!(
            "skeleton-{}x{}-{}",
            self.width, self.height, self.circle
        ));
        shape.with_animation(
            id,
            Animation::new(Duration::from_secs(2)).repeat(),
            |shape, delta| {
                // shadcn's animate-pulse: full opacity, half at the midpoint.
                let wave = (delta * std::f32::consts::TAU).cos() * 0.5 + 0.5;
                shape.opacity(0.5 + 0.5 * wave)
            },
        )
    }
}

/// shadcn's Spinner: a turning arc.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Spinner {
    size: f32,
}

impl Spinner {
    /// A 16-pixel spinner.
    pub fn new() -> Self {
        Self { size: 16.0 }
    }

    /// Sets the diameter in pixels.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

fn arc(bounds: Bounds<Pixels>, start: f32, sweep: f32, width: f32) -> Option<gpui::Path<Pixels>> {
    let center = bounds.center();
    let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - width / 2.0;
    let at = |angle: f32| {
        point(
            center.x + px(radius * angle.cos()),
            center.y + px(radius * angle.sin()),
        )
    };
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(at(start));
    // Short line segments keep the arc smooth at any size.
    let steps = 24_u8;
    for step in 1..=steps {
        path.line_to(at(start + sweep * f32::from(step) / f32::from(steps)));
    }
    path.build().ok()
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        static EPOCH: OnceLock<Instant> = OnceLock::new();
        let color = Tokens::get(cx).muted_foreground;
        let width = (self.size / 8.0).max(1.5);
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let turns = EPOCH.get_or_init(Instant::now).elapsed().as_secs_f32() / 0.9;
                let start = turns.fract() * std::f32::consts::TAU;
                if let Some(path) = arc(bounds, start, 4.5, width) {
                    window.paint_path(path, color);
                }
                window.request_animation_frame();
            },
        )
        .flex_none()
        .size(px(self.size))
    }
}

/// shadcn's Progress: a filled track.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Progress {
    value: f32,
    width: Option<f32>,
}

impl Progress {
    /// A bar `value` full, from 0 to 1.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            width: None,
        }
    }

    /// Sets the width in pixels; it fills its parent otherwise.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::tokens::ensure_installed(cx);
        let t = Tokens::get(cx);
        // Zed's bar has no fill color of its own beyond status colors; the
        // track and fill keep shadcn's accent tint so progress reads as the
        // theme's highlight.
        let bar = ui::ProgressBar::new("progress", self.value, 1.0, cx)
            .bg_color(t.primary.opacity(0.2))
            .fg_color(t.primary);
        let frame = div().flex_none().child(bar);
        match self.width {
            Some(width) => frame.w(px(width)),
            None => frame.w_full(),
        }
    }
}
