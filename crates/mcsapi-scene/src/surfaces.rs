//! Drawing client surfaces and the cursor into a frame.

use mcsapi::Geometry;
use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::{
        Frame, Texture,
        element::{Element, RenderElement},
        gles::{GlesFrame, GlesRenderer},
    },
    utils::{Physical, Point, Rectangle, Scale, Transform},
};

use crate::cursor;
use mcsapi_shell::Motion;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Draws the cursor into `frame`, which shows the scene from `origin` on.
/// What it is drawn from must be held until the frame is on screen.
/// # Errors
/// When the renderer cannot draw it.
pub fn draw_cursor(
    frame: &mut GlesFrame<'_, '_>,
    cursor: &cursor::Drawn,
    origin: Point<i32, Physical>,
) -> Result {
    match cursor {
        cursor::Drawn::Hidden | cursor::Drawn::Painted => {}
        cursor::Drawn::Surface(elements) => {
            for element in elements.iter().rev() {
                let mut dst = element.geometry(Scale::from(1.0));
                dst.loc -= origin;
                let whole = Rectangle::from_size(dst.size);
                element.draw(frame, element.src(), dst, &[whole], &[])?;
            }
        }
        cursor::Drawn::Image {
            texture, at, size, ..
        } => Frame::render_texture_from_to(
            frame,
            texture,
            Rectangle::from_size(texture.size()).to_f64(),
            Rectangle::new(*at - origin, *size),
            &[Rectangle::from_size(*size)],
            &[],
            Transform::Normal,
            1.0,
        )?,
    }
    Ok(())
}

/// Draws one window's surfaces; Smithay lists them topmost first.
///
/// # Errors
///
/// When the renderer cannot draw one of them.
pub fn draw_surfaces(
    frame: &mut GlesFrame<'_, '_>,
    elements: &[impl RenderElement<GlesRenderer>],
    scale: Scale<f64>,
    clip: Option<Rectangle<i32, Physical>>,
) -> Result {
    draw_moved_surfaces(frame, elements, scale, None, clip)
}

/// [`draw_surfaces`], stretched from the window's frame to where its
/// [`Motion`] draws it. Their alpha was given when the elements were made.
/// # Errors
/// When the renderer cannot draw one of them.
pub fn draw_moved_surfaces(
    frame: &mut GlesFrame<'_, '_>,
    elements: &[impl RenderElement<GlesRenderer>],
    scale: Scale<f64>,
    motion: Option<(Geometry, Motion)>,
    clip: Option<Rectangle<i32, Physical>>,
) -> Result {
    for element in elements.iter().rev() {
        let mut dst = element.geometry(scale);
        if let Some((window, m)) = motion {
            dst = moved_rect(window, m, dst);
            if dst.is_empty() {
                continue;
            }
        }
        // Only within `clip`, relative to the surface as Smithay takes it.
        let damage = match clip {
            None => Rectangle::from_size(dst.size),
            Some(clip) => match clip.intersection(dst) {
                Some(part) => Rectangle::new(part.loc - dst.loc, part.size),
                None => continue,
            },
        };
        element.draw(frame, element.src(), dst, &[damage], &[])?;
    }
    Ok(())
}

/// Where `m` draws `r`, a rectangle within `window`'s frame, rounded
/// outward to whole pixels so neighbouring surfaces leave no seam.
fn moved_rect(
    window: Geometry,
    m: Motion,
    r: Rectangle<i32, Physical>,
) -> Rectangle<i32, Physical> {
    let drawn_at = |x: i32, y: i32| m.map(window, (x.nearest(), y.nearest()));
    let (left, top) = drawn_at(r.loc.x, r.loc.y);
    let (right, bottom) = drawn_at(r.loc.x + r.size.w, r.loc.y + r.size.h);
    let [x0, y0] = [left, top].map(|side| Nearest::<i32>::nearest(side.floor()));
    let [x1, y1] = [right, bottom].map(|side| Nearest::<i32>::nearest(side.ceil()));
    Rectangle::new((x0, y0).into(), ((x1 - x0).max(0), (y1 - y0).max(0)).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moved_surface_covers_whole_pixels() {
        let window = Geometry::new((0, 0).into(), (300, 300).into());
        let m = Motion {
            shown: Geometry::new((10, 10).into(), (200, 200).into()),
            opacity: 255,
        };
        let r = moved_rect(window, m, Rectangle::new((0, 30).into(), (300, 270).into()));
        assert_eq!(r, Rectangle::new((10, 30).into(), (200, 180).into()));
        let odd = moved_rect(window, m, Rectangle::new((1, 1).into(), (1, 1).into()));
        assert_eq!(odd, Rectangle::new((10, 10).into(), (2, 2).into()));
    }
}
