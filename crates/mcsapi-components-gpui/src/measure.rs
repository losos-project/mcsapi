//! Sizes that follow the desktop's [`Density`].

use std::cell::Cell;

use gpui::{DefiniteLength, Pixels, px, relative};
use mcsapi_ui::theme::Density;

thread_local! {
    /// GPUI draws every window on one thread, and they share one theme.
    static DENSITY: Cell<Density> = const { Cell::new(Density::Roomy) };
}

/// Sizes as a touchscreen needs them, in pixels, made smaller where there is
/// none. Everything a component or an app spaces, writes or offers to press
/// takes its size from here; hairlines, radii and icons are plain [`px`].
///
/// [`Tokens::install`](crate::Tokens::install) says which density it is.
#[derive(Clone, Copy, Debug)]
pub struct Measure;

impl Measure {
    /// The density things are drawn at now.
    #[must_use]
    pub fn density() -> Density {
        DENSITY.get()
    }

    /// A gap, a margin or a padding.
    #[must_use]
    pub fn space(pixels: f32) -> Pixels {
        px(Self::density().space(pixels))
    }

    /// The size of letters. A theme's own fonts are at their size already.
    #[must_use]
    pub fn text(pixels: f32) -> Pixels {
        px(Self::density().text(pixels))
    }

    /// The height of a row, a field or a button.
    #[must_use]
    pub fn control(pixels: f32) -> Pixels {
        px(Self::density().control(pixels))
    }

    /// The height of a line in a paragraph.
    #[must_use]
    pub fn leading() -> DefiniteLength {
        relative(Self::density().leading())
    }

    /// Draws at `density` from now on.
    pub(crate) fn follow(density: Density) {
        DENSITY.set(density);
    }
}
