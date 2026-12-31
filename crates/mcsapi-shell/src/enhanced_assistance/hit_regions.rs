//! Where the overlay takes the pointer, and where clicks pass through it.

use mcsapi::Geometry;

use mcsapi_canvas::{Pos2, Rect, Vec2};
use mcsapi_nearest::Nearest;

/// Interactive rectangles reported by the topmost Enhanced Assistance overlay.
///
/// Pointer events inside any rectangle are routed to the overlay (e.g. a
/// floating Stop button or input pill); pointer events outside all rectangles
/// pass straight through to underlying windows and shell chrome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitRegions {
    rects: Vec<Rect>,
}

impl HitRegions {
    /// Creates a new hit-region set from logical rectangles.
    #[must_use]
    pub fn new(rects: Vec<Rect>) -> Self {
        Self { rects }
    }

    /// Builds hit regions from integer logical geometries.
    #[must_use]
    pub fn from_geometries(geometries: &[Geometry]) -> Self {
        let rects = geometries
            .iter()
            .filter(|g| g.size.w > 0 && g.size.h > 0)
            .map(|g| {
                let [x, y, w, h] = [g.loc.x, g.loc.y, g.size.w, g.size.h].map(Nearest::nearest);
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
            })
            .collect();
        Self { rects }
    }

    /// Replaces the current interactive rectangles.
    pub fn set(&mut self, rects: Vec<Rect>) {
        self.rects = rects;
    }

    /// Removes all interactive rectangles (full click-through).
    pub fn clear(&mut self) {
        self.rects.clear();
    }

    /// Whether `pos` falls inside an interactive overlay rectangle.
    #[must_use]
    pub fn contains(&self, pos: Pos2) -> bool {
        self.rects.iter().any(|rect| rect.contains(pos))
    }

    /// The current interactive rectangles.
    #[must_use]
    pub fn rects(&self) -> &[Rect] {
        &self.rects
    }

    /// Whether there are no interactive rectangles.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rects.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_regions_route_inside_and_pass_through_outside() {
        let pill = Rect::from_min_size(Pos2::new(500.0, 20.0), Vec2::new(200.0, 44.0));
        let stop = Rect::from_min_size(Pos2::new(710.0, 20.0), Vec2::new(80.0, 44.0));
        let mut regions = HitRegions::new(vec![pill, stop]);

        assert!(regions.contains(Pos2::new(550.0, 40.0)));
        assert!(regions.contains(Pos2::new(750.0, 30.0)));
        assert!(!regions.contains(Pos2::new(100.0, 100.0)));
        assert!(!regions.contains(Pos2::new(705.0, 40.0)));

        regions.clear();
        assert!(regions.is_empty());
        assert!(!regions.contains(Pos2::new(550.0, 40.0)));
    }

    #[test]
    fn hit_regions_ignore_non_positive_geometries() {
        let regions = HitRegions::from_geometries(&[
            Geometry::new((10, 20).into(), (100, 50).into()),
            Geometry::new((0, 0).into(), (0, 50).into()),
            Geometry::new((0, 0).into(), (50, 0).into()),
        ]);
        assert_eq!(regions.rects().len(), 1);
        assert!(regions.contains(Pos2::new(50.0, 40.0)));
        assert!(!regions.contains(Pos2::new(5.0, 5.0)));
    }
}
