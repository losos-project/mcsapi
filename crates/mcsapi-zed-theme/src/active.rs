//! The active theme: installing it and reading it.

use std::sync::Arc;

use gpui::{App, AssetSource, BorrowAppContext, Global};

use crate::{Theme, init_mcsapi};

/// Which themes should be loaded. This is used primarily for testing.
pub enum LoadThemes {
    /// Only load the base theme.
    ///
    /// No user themes will be loaded.
    JustBase,

    /// Load all of the built-in themes.
    All(Box<dyn AssetSource>),
}

/// Initialize the theme system with the default mcsapi theme.
///
/// Zed loads themes from a registry here; mcsapi has no registry, so both
/// variants install [`theme_from_mcsapi`] of the default mcsapi theme, and
/// [`init_mcsapi`] installs any other.
pub fn init(themes_to_load: LoadThemes, cx: &mut App) {
    // The assets would hold Zed's bundled JSON themes, which mcsapi replaces.
    drop(themes_to_load);
    init_mcsapi(&mcsapi_theme::Theme::default(), cx);
}

/// Implementing this trait allows accessing the active theme.
pub trait ActiveTheme {
    /// Returns the active theme.
    fn theme(&self) -> &Arc<Theme>;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Arc<Theme> {
        GlobalTheme::theme(self)
    }
}

/// The active theme.
pub struct GlobalTheme {
    theme: Arc<Theme>,
}

impl Global for GlobalTheme {}

impl GlobalTheme {
    /// Creates a new [`GlobalTheme`] with the given theme.
    #[must_use]
    pub fn new(theme: Arc<Theme>) -> Self {
        Self { theme }
    }

    /// Updates the active theme.
    pub fn update_theme(cx: &mut App, theme: Arc<Theme>) {
        if cx.has_global::<Self>() {
            cx.update_global::<Self, _>(|this, _| this.theme = theme);
        } else {
            cx.set_global(Self::new(theme));
        }
    }

    /// Returns the active theme.
    pub fn theme(cx: &App) -> &Arc<Theme> {
        &cx.global::<Self>().theme
    }
}
