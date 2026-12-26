use std::iter::FusedIterator;

use crate::{Error, Geometry, WindowId};

/// A window and its proposed logical geometry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placement {
    /// The window to configure.
    pub window: WindowId,
    /// Bounds to apply through the host's Smithay configure/rendering path.
    pub geometry: Geometry,
}

/// Simple xmonad-like tiling policies.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Layout {
    /// Successive splits alternating horizontal and vertical, forming a spiral.
    ///
    /// The first window takes the left half, the next takes the top half of the
    /// remainder, the next the left half of that, and so on. The last window
    /// fills whatever is left. A single window fills the output.
    #[default]
    Spiral,
    /// One main window on the left, with the rest stacked vertically on the right.
    ///
    /// The main pane receives half the width, rounding down. A single window
    /// fills the output. Remainder pixels are distributed from the top.
    Tall,
    /// Every window fills the output; the host displays only the focused one.
    Monocle,
}

impl Layout {
    /// Returns lazy placements with no intermediate collection or allocation.
    ///
    /// # Errors
    /// When the bounds are not positive or their edges do not fit in `i32`, or
    /// when a tile of [`Layout::Tall`] would not get a logical pixel.
    pub fn arrange<I>(self, bounds: Geometry, windows: I) -> Result<Placements<I::IntoIter>, Error>
    where
        I: IntoIterator<Item = WindowId>,
        I::IntoIter: ExactSizeIterator,
    {
        let windows = windows.into_iter();
        let (width, height) = (bounds.size.w, bounds.size.h);
        if width <= 0
            || height <= 0
            || bounds.loc.x.checked_add(width).is_none()
            || bounds.loc.y.checked_add(height).is_none()
        {
            return Err(Error::InvalidGeometry);
        }
        let count = windows.len();
        let stack_fits = || i32::try_from(count - 1).is_ok_and(|stacked| stacked <= height);
        if self == Self::Tall && count > 1 && (width < 2 || !stack_fits()) {
            return Err(Error::InsufficientSpace);
        }
        // Spiral can produce sub-pixel-sized tiles with many windows; the host
        // is expected to handle or clamp them, as with Tall's stack.
        Ok(Placements {
            windows,
            layout: self,
            bounds,
            count,
            index: 0,
        })
    }
}

/// An allocation-free iterator over validated logical window placements.
#[derive(Clone, Debug)]
pub struct Placements<I> {
    windows: I,
    layout: Layout,
    bounds: Geometry,
    count: usize,
    index: usize,
}

impl<I: ExactSizeIterator<Item = WindowId>> Iterator for Placements<I> {
    type Item = Placement;

    fn next(&mut self) -> Option<Self::Item> {
        let window = self.windows.next()?;
        let geometry = match self.layout {
            Layout::Monocle => self.bounds,
            Layout::Tall => tall_geometry(self.bounds, self.count, self.index),
            Layout::Spiral => spiral_geometry(self.bounds, self.count, self.index),
        };
        self.index += 1;
        Some(Placement { window, geometry })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.windows.size_hint()
    }
}

/// Computes the geometry of the `index`-th window in a tall layout: the main
/// window, then the stack from the top, whose first windows are a pixel higher
/// where the height does not divide evenly.
fn tall_geometry(bounds: Geometry, count: usize, index: usize) -> Geometry {
    if count <= 1 {
        return bounds;
    }
    let main_width = bounds.size.w / 2;
    if index == 0 {
        return Geometry::new(bounds.loc, (main_width, bounds.size.h).into());
    }
    // `arrange` has checked that there are no more windows than pixels.
    let stacked = i32::try_from(count - 1).unwrap_or(i32::MAX);
    let row = i32::try_from(index - 1).unwrap_or(i32::MAX);
    let (height, remainder) = (bounds.size.h / stacked, bounds.size.h % stacked);
    Geometry::new(
        (
            bounds.loc.x + main_width,
            bounds.loc.y + row * height + row.min(remainder),
        )
            .into(),
        (
            bounds.size.w - main_width,
            height + i32::from(row < remainder),
        )
            .into(),
    )
}

/// Compute the geometry of the `index`-th window in a spiral layout.
///
/// Alternating left/top splits of the remaining area. The last window receives
/// the final remainder.
fn spiral_geometry(bounds: Geometry, count: usize, index: usize) -> Geometry {
    if count <= 1 || index >= count {
        return bounds;
    }
    let mut area = bounds;
    let mut horizontal = true; // next split is left/right
    for _ in 0..index {
        let half_w = area.size.w / 2;
        let half_h = area.size.h / 2;
        if horizontal {
            area = Geometry::new(
                (area.loc.x + half_w, area.loc.y).into(),
                (area.size.w - half_w, area.size.h).into(),
            );
        } else {
            area = Geometry::new(
                (area.loc.x, area.loc.y + half_h).into(),
                (area.size.w, area.size.h - half_h).into(),
            );
        }
        horizontal = !horizontal;
    }
    // Now place the current window: if last, the remaining area; else the split-off part.
    if index == count - 1 {
        area
    } else {
        let half_w = area.size.w / 2;
        let half_h = area.size.h / 2;
        if horizontal {
            Geometry::new(area.loc, (half_w, area.size.h).into())
        } else {
            Geometry::new(area.loc, (area.size.w, half_h).into())
        }
    }
}

impl<I: ExactSizeIterator<Item = WindowId>> ExactSizeIterator for Placements<I> {}
impl<I: ExactSizeIterator<Item = WindowId> + FusedIterator> FusedIterator for Placements<I> {}
