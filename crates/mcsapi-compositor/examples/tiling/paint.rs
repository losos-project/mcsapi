//! Painting title bars and the dock.

use mcsapi::Geometry;
use mcsapi_compositor::{
    Placement,
    canvas::{Canvas, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2},
};

use mcsapi_nearest::Nearest;

use super::{Tiling, layout::TITLE_BAR};

impl Tiling {
    fn rect(area: Geometry) -> Rect {
        let (at, size) = (area.loc, area.size);
        let [x, y, w, h] = [at.x, at.y, size.w, size.h].map(Nearest::nearest);
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
    }

    /// A window's title bar and border.
    pub(super) fn title_bar(&self, painter: &Painter, p: &Placement) {
        let frame = Self::rect(p.frame);
        let bar = Rect::from_min_size(frame.min, Vec2::new(frame.width(), TITLE_BAR.nearest()));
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
        let dock = Self::rect(self.dock());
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
