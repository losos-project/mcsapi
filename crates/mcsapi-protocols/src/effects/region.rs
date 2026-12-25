//! What a surface asked to have blurred behind it.

use mcsapi_shell::Blur;
use smithay::{
    reexports::wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle},
    wayland::compositor::{Cacheable, with_states},
};

/// How strongly client-requested backgrounds are blurred (1–10).
const STRENGTH: u8 = 6;

/// A surface's blur region, double-buffered like the rest of its state:
/// rectangles in surface coordinates, none for no blur.
#[derive(Clone, Debug, Default)]
pub(super) struct BlurCachedState {
    pub(super) region: Vec<Rectangle<i32, Logical>>,
}

impl Cacheable for BlurCachedState {
    fn commit(&mut self, _dh: &DisplayHandle) -> Self {
        self.clone()
    }

    fn merge_into(self, into: &mut Self, _dh: &DisplayHandle) {
        *into = self;
    }
}

/// The blurs behind `surface`, whose origin is at `origin`, kept inside
/// `clip`.
#[must_use]
pub fn surface_blurs(
    surface: &WlSurface,
    origin: Point<i32, Logical>,
    clip: Rectangle<i32, Logical>,
) -> Vec<Blur> {
    with_states(surface, |states| {
        states
            .cached_state
            .get::<BlurCachedState>()
            .current()
            .region
            .iter()
            .filter_map(|r| Rectangle::new(r.loc + origin, r.size).intersection(clip))
            .map(|area| Blur {
                area,
                corner_radius: 0,
                strength: STRENGTH,
            })
            .collect()
    })
}
