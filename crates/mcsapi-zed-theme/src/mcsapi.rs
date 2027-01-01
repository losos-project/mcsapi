//! Zed themes built from mcsapi themes.
//!
//! Zed's [`ThemeColors`] has well over a hundred roles; an mcsapi theme has a
//! six-color [`Palette`](mcsapi_theme::Palette) and the shadcn/ui roles derived
//! from it ([`Tokens`]). The roles `ui` components draw with (surfaces,
//! elements, borders, text, icons, scrollbars, status) come from the tokens.
//! Editor, terminal, version-control and vim roles keep Zed's defaults for the
//! theme's appearance, since no mcsapi app draws them yet.

use std::sync::Arc;

use gpui::App;

use crate::{GlobalTheme, SystemAppearance, Theme, set_theme_settings_provider};

mod from_tokens;
mod settings;

pub use from_tokens::{theme_from_mcsapi, theme_from_tokens};
pub use settings::McsapiThemeSettings;

/// Makes `theme` the theme and fonts every `ui` component in `cx` draws
/// with. Call it again after the user changes the theme; open windows pick
/// the new colors up on their next frame.
pub fn init_mcsapi(theme: &mcsapi_theme::Theme, cx: &mut App) {
    install(
        theme_from_mcsapi(theme),
        McsapiThemeSettings::new(&theme.fonts).with_density(theme.density.into()),
        cx,
    );
}

/// Makes `theme` and `settings` active in `cx`, for a theme built by
/// [`theme_from_tokens`] or adjusted after [`theme_from_mcsapi`].
pub fn install(theme: Theme, settings: McsapiThemeSettings, cx: &mut App) {
    *cx.default_global::<crate::GlobalSystemAppearance>() =
        crate::GlobalSystemAppearance(SystemAppearance(theme.appearance));
    GlobalTheme::update_theme(cx, Arc::new(theme));
    set_theme_settings_provider(Box::new(settings), cx);
    cx.refresh_windows();
}

/// Whether [`install`] or [`init_mcsapi`] already ran in `cx`.
pub fn is_installed(cx: &App) -> bool {
    cx.has_global::<GlobalTheme>()
}
