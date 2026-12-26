//! The colour scales the default themes are built from, twelve steps each.

use gpui::{Hsla, Rgba};

use crate::{ColorScale, ColorScaleSet, ColorScales};

mod black_white;
mod blues;
mod cool_grays;
mod greens;
mod metals;
mod natural_grays;
mod oranges;
mod pinks;
mod reds;
mod teals;
mod violets;
mod yellows;

pub(crate) use black_white::{black, white};
pub(crate) use blues::{blue, cyan, sky};
pub(crate) use cool_grays::{gray, mauve, slate};
pub(crate) use greens::{grass, green};
pub(crate) use metals::{bronze, brown, gold};
pub(crate) use natural_grays::{olive, sage, sand};
pub(crate) use oranges::{orange, tomato};
pub(crate) use pinks::{pink, plum, purple};
pub(crate) use reds::{crimson, red, ruby};
pub(crate) use teals::{jade, mint, teal};
pub(crate) use violets::{indigo, iris, violet};
pub(crate) use yellows::{amber, lime, yellow};

type StaticColorScale = [&'static str; 12];

struct StaticColorScaleSet {
    scale: &'static str,
    light: StaticColorScale,
    light_alpha: StaticColorScale,
    dark: StaticColorScale,
    dark_alpha: StaticColorScale,
}

impl TryFrom<StaticColorScaleSet> for ColorScaleSet {
    type Error = anyhow::Error;

    fn try_from(value: StaticColorScaleSet) -> Result<Self, Self::Error> {
        fn to_color_scale(scale: StaticColorScale) -> anyhow::Result<ColorScale> {
            scale
                .into_iter()
                .map(|color| Rgba::try_from(color).map(Hsla::from))
                .collect::<Result<Vec<_>, _>>()
                .map(ColorScale::from_iter)
        }

        Ok(Self::new(
            value.scale,
            to_color_scale(value.light)?,
            to_color_scale(value.light_alpha)?,
            to_color_scale(value.dark)?,
            to_color_scale(value.dark_alpha)?,
        ))
    }
}

/// Color scales used to build the default themes.
#[must_use]
pub fn default_color_scales() -> ColorScales {
    ColorScales {
        gray: gray(),
        mauve: mauve(),
        slate: slate(),
        sage: sage(),
        olive: olive(),
        sand: sand(),
        gold: gold(),
        bronze: bronze(),
        brown: brown(),
        yellow: yellow(),
        amber: amber(),
        orange: orange(),
        tomato: tomato(),
        red: red(),
        ruby: ruby(),
        crimson: crimson(),
        pink: pink(),
        plum: plum(),
        purple: purple(),
        violet: violet(),
        iris: iris(),
        indigo: indigo(),
        blue: blue(),
        cyan: cyan(),
        teal: teal(),
        jade: jade(),
        green: green(),
        grass: grass(),
        lime: lime(),
        mint: mint(),
        sky: sky(),
        black: black(),
        white: white(),
    }
}
