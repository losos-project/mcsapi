//! Components follow the density of the theme that is installed.
#![cfg(feature = "gpui")]

use gpui::{TestAppContext, px};
use mcsapi_components_gpui::{Measure, Tokens, install_theme};
use mcsapi_ui::theme::{Density, Theme};

#[gpui::test]
fn sizes_follow_the_installed_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        install_theme(&Theme::dark(), cx);
        assert_eq!(Measure::control(36.0), px(36.0));
        install_theme(&Theme::dark().compact(), cx);
        assert_eq!(Tokens::get(cx).density, Density::Compact);
        assert_eq!(Measure::control(36.0), px(28.0));
        assert_eq!(Measure::space(12.0), px(8.0));
        Tokens::from_spec(&Theme::light()).install(cx);
        assert_eq!(Measure::text(14.0), px(14.0));
    });
}
