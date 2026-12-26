//! One Dark, the dark theme that is there without any theme file.

use std::sync::Arc;

use gpui::{Hsla, WindowBackgroundAppearance, hsla};

use crate::{
    AccentColors, Appearance, DEFAULT_DARK_THEME, PlayerColors, SystemColors, Theme, ThemeStyles,
};

mod colors;
mod content;
mod syntax;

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

/// The colours One Dark is made of.
struct OneDark {
    bg: Hsla,
    editor: Hsla,
    elevated_surface: Hsla,
    hover: Hsla,
    blue: Hsla,
    gray: Hsla,
    green: Hsla,
    orange: Hsla,
    purple: Hsla,
    red: Hsla,
    teal: Hsla,
    yellow: Hsla,
}

impl OneDark {
    fn new() -> Self {
        Self {
            bg: hsla(215. / 360., 12. / 100., 15. / 100., 1.),
            editor: hsla(220. / 360., 12. / 100., 18. / 100., 1.),
            elevated_surface: hsla(225. / 360., 12. / 100., 17. / 100., 1.),
            hover: hsla(225.0 / 360., 11.8 / 100., 26.7 / 100., 1.0),

            blue: hsla(207.8 / 360., 81. / 100., 66. / 100., 1.0),
            gray: hsla(218.8 / 360., 10. / 100., 40. / 100., 1.0),
            green: hsla(95. / 360., 38. / 100., 62. / 100., 1.0),
            orange: hsla(29. / 360., 54. / 100., 61. / 100., 1.0),
            purple: hsla(286. / 360., 51. / 100., 64. / 100., 1.0),
            red: hsla(355. / 360., 65. / 100., 65. / 100., 1.0),
            teal: hsla(187. / 360., 47. / 100., 55. / 100., 1.0),
            yellow: hsla(39. / 360., 67. / 100., 69. / 100., 1.0),
        }
    }
}

pub(crate) fn zed_default_dark() -> Theme {
    let one_dark = OneDark::new();
    let player = PlayerColors::dark();
    Theme {
        id: "one_dark".to_string(),
        name: DEFAULT_DARK_THEME.into(),
        appearance: Appearance::Dark,
        styles: ThemeStyles {
            window_background_appearance: WindowBackgroundAppearance::Opaque,
            system: SystemColors::default(),
            accents: AccentColors(Arc::from(vec![
                one_dark.blue,
                one_dark.orange,
                one_dark.purple,
                one_dark.teal,
                one_dark.red,
                one_dark.green,
                one_dark.yellow,
            ])),
            colors: one_dark.colors(&player),
            status: one_dark.status(),
            player,
            syntax: Arc::new(one_dark.syntax()),
        },
    }
}
