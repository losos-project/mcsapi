//! A cursor a client drew itself, as a surface. The client picks its size
//! and its hotspot, and it is drawn over everything, so it may only be as
//! large as a cursor and has to be at the pointer: a larger or distant one
//! could cover the shell, or show a pointer where there is none.

use smithay::{
    backend::renderer::{
        element::{Kind, surface::render_elements_from_surface_tree},
        gles::GlesRenderer,
    },
    input::pointer::CursorImageSurfaceData,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Physical, Point, Rectangle, Scale},
    wayland::compositor::with_states,
};

use super::Drawn;

impl Drawn {
    /// How many pixels a client's cursor may take across or down, counted
    /// with the pointer it belongs to. Themes stop at 256 too.
    const LARGEST: i32 = 256;

    /// `surface` as the cursor at `pointer`; `None` when it is too large or
    /// too far from there.
    pub(super) fn surface(
        renderer: &mut GlesRenderer,
        surface: &WlSurface,
        pointer: Point<i32, Logical>,
    ) -> Option<Self> {
        let hotspot = with_states(surface, |states| {
            states
                .data_map
                .get::<CursorImageSurfaceData>()
                .and_then(|d| d.lock().ok().map(|d| d.hotspot))
                .unwrap_or_default()
        });
        let tip = pointer.to_physical(1);
        let near = -Self::LARGEST..=Self::LARGEST;
        if !near.contains(&hotspot.x) || !near.contains(&hotspot.y) {
            return None;
        }
        let drawn = Self::Surface(render_elements_from_surface_tree(
            renderer,
            surface,
            tip - hotspot.to_physical(1),
            Scale::from(1.0),
            1.0,
            Kind::Cursor,
        ));
        drawn
            .area()
            .is_none_or(|area| Self::fits(area, tip))
            .then_some(drawn)
    }

    /// Whether a cursor drawn at `area` is a cursor for a pointer at `tip`.
    fn fits(area: Rectangle<i32, Physical>, tip: Point<i32, Physical>) -> bool {
        let reach = area.merge(Rectangle::new(tip, (1, 1).into())).size;
        reach.w <= Self::LARGEST && reach.h <= Self::LARGEST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_cursor_stays_small_and_at_the_pointer() {
        let tip = Point::from((500, 400));
        let fits = |x, y, w, h| Drawn::fits(Rectangle::new((x, y).into(), (w, h).into()), tip);
        assert!(fits(496, 398, 24, 24));
        assert!(fits(500, 400, 256, 256));
        // As large as the screen, or only as wide.
        assert!(!fits(0, 0, 1280, 800));
        assert!(!fits(400, 400, 257, 24));
        // Small, but its hotspot puts it across the screen.
        assert!(!fits(900, 400, 24, 24));
        assert!(!fits(500, 10, 24, 24));
    }
}
