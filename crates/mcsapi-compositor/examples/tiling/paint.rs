//! Painting title bars and the dock.

use mcsapi_compositor::{
    Placement,
    canvas::{Canvas, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2},
};

use super::{Tiling, layout::TITLE_BAR};

impl Tiling {
    /// A window's title bar and border.
    pub(super) fn title_bar(&self, painter: &Painter, p: &Placement) {
        let g = p.frame;
        let frame = Rect::from_min_size(
            Pos2::new(g.loc.x as f32, g.loc.y as f32),
            Vec2::new(g.size.w as f32, g.size.h as f32),
        );
        let bar = Rect::from_min_size(frame.min, Vec2::new(frame.width(), TITLE_BAR as f32));
        let accent = if p.focused {
            self.theme.accent
        } else {
            self.theme.border
        };
        painter.rect_filled(bar, 6.0, self.theme.surface);
        painter.rect_stroke(frame, 6.0, Stroke::new(1.0, accent), StrokeKind::Inside);
    }

    /// The dock, over what is blurred behind it.
    pub(super) fn paint_dock(&self, canvas: &Canvas) {
        let g = self.dock();
        let dock = Rect::from_min_size(
            Pos2::new(g.loc.x as f32, g.loc.y as f32),
            Vec2::new(g.size.w as f32, g.size.h as f32),
        );
        // A translucent fill over the blurred backdrop.
        let painter = canvas.painter(Order::Background);
        painter.rect_filled(dock, 16.0, self.theme.surface.gamma_multiply(0.55));
        painter.rect_stroke(
            dock,
            16.0,
            Stroke::new(1.0, self.theme.border),
            StrokeKind::Inside,
        );
        // Text is GPUI's (see the `gpui_bar` example), so a lamp each for the
        // blur and for full speed.
        for (at, on) in [(-20.0, self.blur), (20.0, !self.low_power)] {
            let lamp = dock.center() + Vec2::new(at, 0.0);
            if on {
                painter.circle_filled(lamp, 8.0, self.theme.accent);
            }
            painter.circle_stroke(lamp, 8.0, Stroke::new(1.0, self.theme.foreground));
        }
    }
}
