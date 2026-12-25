//! GPUI windows as pictures for the shell's chrome.

use mcsapi_canvas::{TextureId, Vec2};

/// A window of the GPUI app, as the last frame the app drew.
#[derive(Clone, Debug, PartialEq)]
pub struct GpuiPicture {
    /// The window, as the app's events and requests name it.
    pub window: smithay_gpui::WindowId,
    /// What the app calls the window, which tells its windows apart. Empty
    /// when it named none.
    pub title: String,
    /// Paints the picture with [`Painter::image`](mcsapi_canvas::Painter::image) and the full uv
    /// rectangle.
    pub texture: TextureId,
    /// The window's size in logical pixels.
    pub size: Vec2,
    /// Set when the window hangs from another, like a menu under a button:
    /// the shell paints it at its parent's position plus the offset.
    pub popup: Option<smithay_gpui::Popup>,
}

/// What the shell may show of the GPUI app, handed over every frame.
#[derive(Clone, Debug)]
pub struct GpuiPictures {
    /// Sends the app input, resizes and closes.
    pub handle: smithay_gpui::Handle,
    /// The windows that have been drawn at least once.
    pub windows: Vec<GpuiPicture>,
}

/// A GPUI app to run inside the compositor: what starts it, and where its
/// assets come from.
pub struct GpuiApp {
    /// Starts it.
    pub main: Box<dyn FnOnce(&mut smithay_gpui::gpui::App) + Send>,
    /// Where its icons and other assets are loaded from.
    pub assets: Option<std::sync::Arc<dyn smithay_gpui::gpui::AssetSource>>,
}

impl GpuiApp {
    /// An app that `main` starts, on the thread it will run on.
    pub fn new(main: impl FnOnce(&mut smithay_gpui::gpui::App) + Send + 'static) -> Self {
        Self {
            main: Box::new(main),
            assets: None,
        }
    }

    /// Where the app's icons and other assets are loaded from.
    #[must_use]
    pub fn assets(mut self, assets: impl smithay_gpui::gpui::AssetSource) -> Self {
        self.assets = Some(std::sync::Arc::new(assets));
        self
    }
}

impl<F: FnOnce(&mut smithay_gpui::gpui::App) + Send + 'static> From<F> for GpuiApp {
    fn from(main: F) -> Self {
        Self::new(main)
    }
}
