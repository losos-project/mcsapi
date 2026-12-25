//! Blurring what is behind surfaces and the chrome, and how far a change under
//! a blur spreads.

use smithay::utils::{Physical, Rectangle};
use tracing::warn;

use super::stage::reset_gl;
use mcsapi_scene::blurrer;
use mcsapi_shell::Blur;

/// How far around its area a blur reads what it blurs, generously: the
/// strongest dual Kawase pass samples a few dozen pixels out.
const BLUR_REACH: i32 = 96;

/// Whether `blur` reads or covers anything in `area`.
fn blur_reaches(blur: &Blur, area: Rectangle<i32, Physical>) -> bool {
    let g = blur.area;
    Rectangle::<i32, Physical>::new(
        (g.loc.x - BLUR_REACH, g.loc.y - BLUR_REACH).into(),
        (g.size.w + 2 * BLUR_REACH, g.size.h + 2 * BLUR_REACH).into(),
    )
    .overlaps(area)
}

/// The box to draw again when `changed` changed, or none when nothing did on
/// `screen`.
pub(super) fn redrawn_area(
    changed: impl Iterator<Item = Rectangle<i32, Physical>>,
    blurs: &[&Blur],
    screen: Rectangle<i32, Physical>,
) -> Option<Rectangle<i32, Physical>> {
    let area = changed
        .reduce(mcsapi::Rectangle::merge)
        .and_then(|a| a.intersection(screen))?;
    // A blur near the change blurs some of it, and a blur redrawn in
    // part would blur its own output: the area grows to take in each
    // blur it reaches, whole, which then reaches others. A terminal's
    // first line, under the top bar's blur, redraws its line and the
    // bar rather than the screen.
    Some(grow_over_blurs(area, blurs, screen))
}

/// `area`, grown to take in whole each blur that reaches it, and each blur
/// those reach in turn, within `screen`.
fn grow_over_blurs(
    mut area: Rectangle<i32, Physical>,
    blurs: &[&Blur],
    screen: Rectangle<i32, Physical>,
) -> Rectangle<i32, Physical> {
    while let Some(b) = blurs.iter().find(|b| {
        blur_reaches(b, area)
            && !area.contains_rect(blur_rect(b).intersection(screen).unwrap_or(area))
    }) {
        area = area
            .merge(blur_rect(b))
            .intersection(screen)
            .unwrap_or(screen);
    }
    area
}

/// Where a blur draws, on the screen.
pub(super) fn blur_rect(blur: &Blur) -> Rectangle<i32, Physical> {
    let g = blur.area;
    Rectangle::new((g.loc.x, g.loc.y).into(), (g.size.w, g.size.h).into())
}

/// Blurs `blurs` in what the frame being drawn holds so far, creating the
/// blurrer the first time.
pub(super) fn blur_behind(
    blurrer: &mut Option<blurrer::Blurrer>,
    unavailable: &mut bool,
    gl: &glow::Context,
    screen_px: [u32; 2],
    blurs: &[Blur],
) {
    if blurs.is_empty() {
        return;
    }
    if blurrer.is_none() && !*unavailable {
        // SAFETY: the frame's context is current while it is open.
        match unsafe { blurrer::Blurrer::new(gl) } {
            Ok(b) => *blurrer = Some(b),
            Err(e) => {
                *unavailable = true;
                warn!(error = %e, "blur unavailable");
            }
        }
    }
    if let Some(blurrer) = blurrer {
        // SAFETY: as above, with the frame's framebuffer bound.
        if let Err(e) = unsafe { blurrer.apply(gl, screen_px, blurs) } {
            warn!(error = %e, "blur failed");
        }
        reset_gl(gl, screen_px);
    }
}

#[cfg(test)]
mod tests {
    use mcsapi::Geometry;

    use super::*;

    #[test]
    fn a_change_under_a_blurs_reach_takes_in_that_blur_and_the_ones_it_reaches() {
        let screen = Rectangle::from_size((1920, 1080).into());
        let blur = |x, y, w, h| Blur {
            area: Geometry::new((x, y).into(), (w, h).into()),
            corner_radius: 0,
            strength: 5,
        };
        // The top bar, a panel under it, and one far away.
        let bar = blur(0, 0, 1920, 28);
        let panel = blur(1500, 40, 400, 300);
        let far = blur(0, 900, 300, 180);
        let blurs = [&bar, &panel, &far];
        // A terminal's first line, just under the bar: the bar, and the
        // panel within its reach, are drawn again; the far one is not.
        let line = Rectangle::new((0, 41).into(), (12, 13).into());
        let grown = grow_over_blurs(line, &blurs, screen);
        assert_eq!(grown, Rectangle::new((0, 0).into(), (1920, 340).into()));
        // A change out of every blur's reach stays as it is.
        let middle = Rectangle::new((900, 600).into(), (12, 13).into());
        assert_eq!(grow_over_blurs(middle, &blurs, screen), middle);
    }
}
