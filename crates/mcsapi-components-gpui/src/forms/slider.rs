//! A value picked from a range.

use std::{ops::RangeInclusive, rc::Rc};

use gpui::{
    App, Bounds, ElementId, HitboxBehavior, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role, Styled, Window, canvas,
    div, fill, point, prelude::*, px, size,
};

use crate::{Handler, Tokens};

/// shadcn's Slider: a value picked from a range by clicking or dragging.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Slider {
    id: ElementId,
    value: f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    width: f32,
    disabled: bool,
    on_change: Option<Handler<f32>>,
}

impl Slider {
    /// A slider at `value` within `range`. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, value: f32, range: RangeInclusive<f32>) -> Self {
        Self {
            id: id.into(),
            value,
            range,
            step: None,
            width: 200.0,
            disabled: false,
            on_change: None,
        }
    }

    /// Snaps values to multiples of `step` from the start of the range.
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    /// Sets the width in pixels (default 200).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Dims the slider and ignores input when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.disabled = !enabled;
        self
    }

    /// Calls `handler` with the new value while the slider is pressed or dragged.
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

const THUMB: f32 = 16.0;

/// The value under `x` for a slider drawn in `bounds`.
fn slider_value(
    x: Pixels,
    bounds: Bounds<Pixels>,
    range: &RangeInclusive<f32>,
    step: Option<f32>,
) -> f32 {
    let usable = (f32::from(bounds.size.width) - THUMB).max(1.0);
    let t = ((f32::from(x - bounds.left()) - THUMB / 2.0) / usable).clamp(0.0, 1.0);
    let value = range.start() + t * (range.end() - range.start());
    match step {
        Some(step) if step > 0.0 => (range.start()
            + ((value - range.start()) / step).round() * step)
            .clamp(*range.start(), *range.end()),
        _ => value,
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let dragging = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let span = (self.range.end() - self.range.start()).max(f32::EPSILON);
        let fraction = ((self.value - self.range.start()) / span).clamp(0.0, 1.0);
        let track = div()
            .id(self.id.clone())
            .role(Role::Slider)
            .aria_numeric_value(self.value.into())
            .aria_min_numeric_value((*self.range.start()).into())
            .aria_max_numeric_value((*self.range.end()).into())
            .flex_none()
            .w(px(self.width))
            .h(px(20.0));
        let Self {
            range,
            step,
            on_change,
            disabled,
            ..
        } = self;
        let paint = canvas(
            move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| {
                // Quads ignore element opacity, so dim the colors instead.
                let dim = |color: gpui::Hsla| if disabled { color.opacity(0.5) } else { color };
                let track_h = px(6.0);
                let usable = bounds.size.width - px(THUMB);
                let track = Bounds::new(
                    point(bounds.left(), bounds.center().y - track_h / 2.0),
                    size(bounds.size.width, track_h),
                );
                window.paint_quad(fill(track, dim(t.muted)).corner_radii(track_h / 2.0));
                let thumb_x = bounds.left() + usable * fraction;
                let filled = Bounds::new(
                    track.origin,
                    size(thumb_x - bounds.left() + px(THUMB / 2.0), track_h),
                );
                window.paint_quad(fill(filled, dim(t.primary)).corner_radii(track_h / 2.0));
                let thumb = Bounds::new(
                    point(thumb_x, bounds.center().y - px(THUMB / 2.0)),
                    size(px(THUMB), px(THUMB)),
                );
                window.paint_quad(
                    fill(thumb, t.background)
                        .corner_radii(px(THUMB / 2.0))
                        .border_widths(px(2.0))
                        .border_color(dim(t.primary)),
                );
                let Some(handler) = on_change.filter(|_| !disabled) else {
                    return;
                };
                window.set_cursor_style(gpui::CursorStyle::PointingHand, &hitbox);
                {
                    let (dragging, handler, range) =
                        (dragging.clone(), handler.clone(), range.clone());
                    let hitbox = hitbox.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase.bubble()
                            && event.button == MouseButton::Left
                            && hitbox.is_hovered(window)
                        {
                            dragging.update(cx, |d, _| *d = true);
                            handler(
                                &slider_value(event.position.x, bounds, &range, step),
                                window,
                                cx,
                            );
                        }
                    });
                }
                {
                    let (dragging, handler, range) =
                        (dragging.clone(), handler.clone(), range.clone());
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase.bubble()
                            && *dragging.read(cx)
                            && event.pressed_button == Some(MouseButton::Left)
                        {
                            handler(
                                &slider_value(event.position.x, bounds, &range, step),
                                window,
                                cx,
                            );
                        }
                    });
                }
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase.bubble() && *dragging.read(cx) {
                        dragging.update(cx, |d, _| *d = false);
                    }
                });
            },
        );
        track.child(paint.size_full())
    }
}
