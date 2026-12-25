//! The colours of themes that do not choose their own.

use gpui::Hsla;

use crate::ColorScaleSet;

mod dark;
mod light;
mod scales;

pub use scales::default_color_scales;
pub(crate) use scales::{
    amber, black, blue, cyan, gold, grass, gray, green, indigo, iris, jade, lime, orange, pink,
    purple, red, sand, tomato, violet, white, yellow,
};

pub(crate) fn neutral() -> ColorScaleSet {
    sand()
}

const ADDED_COLOR: Hsla = Hsla {
    h: 134. / 360.,
    s: 0.55,
    l: 0.40,
    a: 1.0,
};

const WORD_ADDED_COLOR: Hsla = Hsla {
    h: 134. / 360.,
    s: 0.55,
    l: 0.40,
    a: 0.35,
};

const MODIFIED_COLOR: Hsla = Hsla {
    h: 48. / 360.,
    s: 0.76,
    l: 0.47,
    a: 1.0,
};

const REMOVED_COLOR: Hsla = Hsla {
    h: 350. / 360.,
    s: 0.88,
    l: 0.25,
    a: 1.0,
};

const WORD_DELETED_COLOR: Hsla = Hsla {
    h: 350. / 360.,
    s: 0.88,
    l: 0.25,
    a: 0.80,
};
