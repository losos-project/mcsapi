//! The one display the app sees: the compositor's output.

use std::time::Duration;

use gpui::{Bounds, DisplayId, Pixels, PlatformDisplay, Point, Size, px};
use uuid::Uuid;

/// The compositor's output as GPUI's single display.
#[derive(Debug)]
pub(crate) struct OutputDisplay {
    bounds: Bounds<Pixels>,
}

impl OutputDisplay {
    pub(crate) fn new(width: f32, height: f32) -> Self {
        Self {
            bounds: Bounds::new(Point::default(), Size::new(px(width), px(height))),
        }
    }
}

impl PlatformDisplay for OutputDisplay {
    fn id(&self) -> DisplayId {
        DisplayId::new(0)
    }

    fn uuid(&self) -> anyhow::Result<Uuid> {
        Ok(Uuid::nil())
    }

    fn bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    fn refresh_interval(&self) -> Option<Duration> {
        // The compositor says when to draw, see `WindowState::tick`.
        None
    }
}
