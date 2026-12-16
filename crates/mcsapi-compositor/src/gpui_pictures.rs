//! GPUI windows as pictures for the shell's chrome.

use crate::egui;

/// A window of the GPUI app, as the last frame the app drew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuiPicture {
    /// The window, as the app's events and requests name it.
    pub window: smithay_gpui::WindowId,
    /// Paints the picture with [`egui::Painter::image`] and the full uv
    /// rectangle.
    pub texture: egui::TextureId,
    /// The window's size in logical pixels.
    pub size: egui::Vec2,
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

/// Starts the GPUI app, on the thread it will run on.
pub(crate) type GpuiMain = Box<dyn FnOnce(&mut smithay_gpui::gpui::App) + Send>;
