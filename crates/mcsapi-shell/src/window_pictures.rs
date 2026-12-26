//! What the windows show, for the chrome.

use mcsapi_canvas::{Pos2, Rect, TextureId, Vec2};

/// The screen with every window drawn and nothing over them (no panels, no
/// chrome), for the chrome to show what windows hold: an overview's live
/// thumbnails. See [`Shell::wants_window_pictures`](crate::Shell::wants_window_pictures).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowPictures {
    /// Drawable with the chrome's painter; this frame's windows are copied
    /// into it before the chrome is drawn.
    pub texture: TextureId,
    /// The screen's size, logical.
    pub size: Vec2,
}

impl WindowPictures {
    /// The texture coordinates of `area` (logical, output-relative), for
    /// [`Painter::image`](mcsapi_canvas::Painter::image).
    #[must_use]
    pub fn uv(&self, area: Rect) -> Rect {
        let u = |x: f32| x / self.size.x;
        // The copy keeps GL's rows, which run bottom to top.
        let v = |y: f32| 1.0 - y / self.size.y;
        Rect::from_min_max(
            Pos2::new(u(area.min.x), v(area.min.y)),
            Pos2::new(u(area.max.x), v(area.max.y)),
        )
    }
}
