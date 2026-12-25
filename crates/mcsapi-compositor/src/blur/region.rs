//! What a blur covers, what it reads around that, and how strong it is.

use mcsapi::Geometry;

/// A screen area whose backdrop is blurred before the chrome is painted.
///
/// Paint the panel itself in [`Shell::chrome`](crate::Shell::chrome) with a translucent fill; the
/// fill's alpha sets how much of the blurred backdrop shows through.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Blur {
    /// Area in logical, output-relative coordinates.
    pub area: Geometry,
    /// Corner radius, matching the panel's rounded corners.
    pub corner_radius: u8,
    /// Blur strength from 1 (slight) to 10 (heavy); 0 draws nothing.
    pub strength: u8,
}

/// The most halving passes; four already blur over 16× the pixel offset.
pub(super) const MAX_PASSES: u32 = 4;

/// Pass count and sample offset for a [`Blur::strength`] (1–10).
pub(crate) fn passes(strength: u8) -> (u32, f32) {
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

/// The region to blur and the area to sample for it, in framebuffer
/// coordinates, or `None` when the region is off screen.
pub(crate) fn regions(blur: &Blur, screen: [u32; 2]) -> Option<(GlRect, GlRect)> {
    let (sw, sh) = (screen[0] as i32, screen[1] as i32);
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
    let margin = (offset * (1 << passes) as f32).ceil() as i32 * 2;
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
}
