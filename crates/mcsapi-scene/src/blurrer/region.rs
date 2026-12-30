//! What a blur covers, what it reads around that, and how strong it is.

use mcsapi_nearest::Nearest;
use mcsapi_shell::Blur;
use smithay::utils::{Physical, Rectangle};

/// The most halving passes; four already blur over 16× the pixel offset.
pub(super) const MAX_PASSES: u32 = 4;

/// Pass count and sample offset for a [`Blur::strength`] (1–10).
pub fn passes(strength: u8) -> (u32, f32) {
    let strength = strength.clamp(1, 10);
    let passes = match strength {
        1..=2 => 1,
        3..=4 => 2,
        5..=7 => 3,
        _ => MAX_PASSES,
    };
    (passes, 1.0 + f32::from(strength) * 0.25)
}

/// A rectangle in framebuffer pixels, origin at the bottom left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GlRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl From<GlRect> for Rectangle<i32, Physical> {
    fn from(rect: GlRect) -> Self {
        Self::new((rect.x, rect.y).into(), (rect.w, rect.h).into())
    }
}

/// The rounded rectangle a blur is cut to, in framebuffer coordinates.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    /// Its left, its bottom, its width and its height.
    pub rect: [f32; 4],
    /// Of its corners, at most half of its shorter side.
    pub radius: f32,
}

impl Shape {
    pub fn of(blur: &Blur, screen_height: u32) -> Self {
        let (at, size) = (blur.area.loc, blur.area.size);
        let [x, y, w, h]: [f32; 4] = [at.x, at.y, size.w, size.h].map(Nearest::nearest);
        let screen_height: f32 = screen_height.nearest();
        Self {
            rect: [x, screen_height - (y + h), w, h],
            radius: f32::from(blur.corner_radius)
                .min(w.max(0.0) / 2.0)
                .min(h.max(0.0) / 2.0),
        }
    }
}

/// The region to blur and the area to sample for it, in framebuffer
/// coordinates, or `None` when the region is off screen.
pub fn regions(blur: &Blur, screen: [u32; 2]) -> Option<(GlRect, GlRect)> {
    let [sw, sh] = screen.map(Nearest::<i32>::nearest);
    let g = blur.area;
    let (x0, x1) = (g.loc.x.max(0), g.loc.x.saturating_add(g.size.w).min(sw));
    let (top, bottom) = (g.loc.y.max(0), g.loc.y.saturating_add(g.size.h).min(sh));
    if x1 <= x0 || bottom <= top {
        return None;
    }
    // The canvas and the framebuffer disagree on which way y grows.
    let region = GlRect {
        x: x0,
        y: sh - bottom,
        w: x1 - x0,
        h: bottom - top,
    };
    let (passes, offset) = passes(blur.strength);
    let reach: i32 = (offset * f32::from(1_u8 << passes)).ceil().nearest();
    let margin = reach * 2;
    let sx0 = (region.x - margin).max(0);
    let sy0 = (region.y - margin).max(0);
    let sx1 = (region.x + region.w + margin).min(sw);
    let sy1 = (region.y + region.h + margin).min(sh);
    let sample = GlRect {
        x: sx0,
        y: sy0,
        w: sx1 - sx0,
        h: sy1 - sy0,
    };
    Some((region, sample))
}

#[cfg(test)]
mod tests {
    use mcsapi::Geometry;

    use super::*;

    fn blur(x: i32, y: i32, w: i32, h: i32, strength: u8) -> Blur {
        Blur {
            area: Geometry::new((x, y).into(), (w, h).into()),
            corner_radius: 0,
            strength,
        }
    }

    #[test]
    fn stronger_blurs_use_more_passes() {
        let mut last = (0, 0.0);
        for strength in 1..=10 {
            let p = passes(strength);
            assert!(p.0 >= last.0 && p.1 > last.1, "strength {strength}");
            assert!((1..=MAX_PASSES).contains(&p.0));
            last = p;
        }
        assert_eq!(passes(0), passes(1));
        assert_eq!(passes(200), passes(10));
    }

    #[test]
    fn regions_flip_y_and_add_a_clamped_margin() {
        let (region, sample) = regions(&blur(0, 0, 1280, 32, 6), [1280, 800]).unwrap();
        assert_eq!(
            region,
            GlRect {
                x: 0,
                y: 768,
                w: 1280,
                h: 32
            }
        );
        assert_eq!((sample.x, sample.w), (0, 1280));
        assert_eq!(sample.y + sample.h, 800);
        assert!(sample.y < region.y);
    }

    #[test]
    fn off_screen_regions_are_skipped_and_partial_ones_clipped() {
        assert_eq!(regions(&blur(2000, 0, 100, 100, 5), [1280, 800]), None);
        assert_eq!(regions(&blur(0, 0, 0, 100, 5), [1280, 800]), None);
        let (region, _) = regions(&blur(-50, 700, 100, 200, 5), [1280, 800]).unwrap();
        assert_eq!(
            region,
            GlRect {
                x: 0,
                y: 0,
                w: 50,
                h: 100
            }
        );
    }

    #[test]
    fn the_shape_is_measured_from_the_bottom_of_the_screen() {
        let shape = Shape::of(&blur(10, 20, 30, 40, 1), 800);
        assert_eq!(
            shape.rect.map(f32::to_bits),
            [10.0, 740.0, 30.0, 40.0].map(f32::to_bits)
        );
    }
}
