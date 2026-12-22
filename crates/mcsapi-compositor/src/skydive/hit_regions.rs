//! Where the overlay takes the pointer, and where clicks pass through it.

use mcsapi::Geometry;

use crate::egui;

/// Interactive rectangles reported by the topmost Skydive overlay.
///
/// Pointer events inside any rectangle are routed to the overlay (e.g. a
/// floating Stop button or input pill); pointer events outside all rectangles
/// pass straight through to underlying windows and shell chrome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitRegions {
    rects: Vec<egui::Rect>,
}

impl HitRegions {
    /// Creates a new hit-region set from logical rectangles.
    #[must_use]
    pub fn new(rects: Vec<egui::Rect>) -> Self {
        Self { rects }
    }

    /// Builds hit regions from integer logical geometries.
    #[must_use]
    pub fn from_geometries(geometries: &[Geometry]) -> Self {
        let rects = geometries
            .iter()
            .filter(|g| g.size.w > 0 && g.size.h > 0)
            .map(|g| {
                egui::Rect::from_min_size(
                    egui::pos2(g.loc.x as f32, g.loc.y as f32),
                    egui::vec2(g.size.w as f32, g.size.h as f32),
                )
            })
            .collect();
        Self { rects }
    }

    /// Replaces the current interactive rectangles.
    pub fn set(&mut self, rects: Vec<egui::Rect>) {
        self.rects = rects;
    }

    /// Removes all interactive rectangles (full click-through).
    pub fn clear(&mut self) {
        self.rects.clear();
    }

    /// Whether `pos` falls inside an interactive overlay rectangle.
    #[must_use]
    pub fn contains(&self, pos: egui::Pos2) -> bool {
        self.rects.iter().any(|rect| rect.contains(pos))
    }

    /// The current interactive rectangles.
    #[must_use]
    pub fn rects(&self) -> &[egui::Rect] {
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
        let pill = egui::Rect::from_min_size(egui::pos2(500.0, 20.0), egui::vec2(200.0, 44.0));
        let stop = egui::Rect::from_min_size(egui::pos2(710.0, 20.0), egui::vec2(80.0, 44.0));
        let mut regions = HitRegions::new(vec![pill, stop]);

        assert!(regions.contains(egui::pos2(550.0, 40.0)));
        assert!(regions.contains(egui::pos2(750.0, 30.0)));
        assert!(!regions.contains(egui::pos2(100.0, 100.0)));
        assert!(!regions.contains(egui::pos2(705.0, 40.0)));

        regions.clear();
        assert!(regions.is_empty());
        assert!(!regions.contains(egui::pos2(550.0, 40.0)));
    }

    #[test]
    fn hit_regions_ignore_non_positive_geometries() {
        let regions = HitRegions::from_geometries(&[
            Geometry::new((10, 20).into(), (100, 50).into()),
            Geometry::new((0, 0).into(), (0, 50).into()),
            Geometry::new((0, 0).into(), (50, 0).into()),
        ]);
        assert_eq!(regions.rects().len(), 1);
        assert!(regions.contains(egui::pos2(50.0, 40.0)));
        assert!(!regions.contains(egui::pos2(5.0, 5.0)));
    }
}
