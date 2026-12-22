//! What the app tells the compositor.

use gpui::{CursorStyle, accesskit::TreeUpdate};

use crate::Popup;

/// Names a window the app opened; the compositor keys its textures by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// One drawn picture of a window.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Width in device pixels.
    pub width: u32,
    /// Height in device pixels.
    pub height: u32,
    /// Device pixels per logical pixel.
    pub scale: f32,
    /// Eight-bit RGBA, rows from the top, `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

impl Frame {
    /// Makes the picture's backdrop see-through: every pixel of the colour
    /// of its top left corner becomes transparent (`0, 0, 0, 0`, which is
    /// also premultiplied alpha), and the rest stays opaque.
    ///
    /// GPUI's headless renderer draws no alpha, so a window cannot be
    /// translucent. One that asks for a transparent background paints the
    /// backdrop in a single colour and leaves the compositor to draw what it
    /// wants under it. Anti-aliased edges keep a little of the backdrop.
    pub fn see_through(&mut self) {
        let Some(key) = self.rgba.first_chunk::<3>().copied() else {
            return;
        };
        for pixel in self.rgba.as_chunks_mut::<4>().0 {
            if pixel[..3] == key {
                *pixel = [0; 4];
            }
        }
    }
}

/// The pointer shape the window under the pointer asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    /// The ordinary arrow.
    #[default]
    Arrow,
    /// A hand over something clickable.
    Hand,
    /// An I-beam over text.
    Text,
    /// A cross for picking a point.
    Crosshair,
    /// An open hand for something that can be dragged.
    Grab,
    /// A closed hand while it is dragged.
    Grabbing,
    /// Left and right edges.
    ResizeHorizontal,
    /// Top and bottom edges.
    ResizeVertical,
    /// Nothing may be dropped here.
    NotAllowed,
}

impl From<CursorStyle> for Cursor {
    fn from(style: CursorStyle) -> Self {
        match style {
            CursorStyle::PointingHand => Self::Hand,
            CursorStyle::IBeam | CursorStyle::IBeamCursorForVerticalLayout => Self::Text,
            CursorStyle::Crosshair => Self::Crosshair,
            CursorStyle::OpenHand => Self::Grab,
            CursorStyle::ClosedHand => Self::Grabbing,
            CursorStyle::ResizeLeftRight
            | CursorStyle::ResizeLeft
            | CursorStyle::ResizeRight
            | CursorStyle::ResizeColumn => Self::ResizeHorizontal,
            CursorStyle::ResizeUpDown
            | CursorStyle::ResizeUp
            | CursorStyle::ResizeDown
            | CursorStyle::ResizeRow => Self::ResizeVertical,
            CursorStyle::OperationNotAllowed => Self::NotAllowed,
            _ => Self::Arrow,
        }
    }
}

/// A message from the app to the compositor.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The app opened a window. Sizes are logical pixels.
    Opened {
        /// The new window.
        window: WindowId,
        /// Its title, possibly empty.
        title: String,
        /// Width, in logical pixels.
        width: f32,
        /// Height, in logical pixels.
        height: f32,
        /// Device pixels per logical pixel.
        scale: f32,
        /// Set when the window hangs from another, like a menu.
        popup: Option<Popup>,
    },
    /// The window changed and wants a [`Request::Tick`](crate::Request::Tick) to draw it.
    FrameWanted(WindowId),
    /// A new picture of the window.
    Frame {
        /// The window drawn.
        window: WindowId,
        /// What it looks like now.
        frame: Frame,
    },
    /// The window's title changed.
    Title {
        /// The window renamed.
        window: WindowId,
        /// Its new title.
        title: String,
    },
    /// What a screen reader is told of the window, from now on. Its elements
    /// are the ones with an id and a role.
    Access {
        /// The window described.
        window: WindowId,
        /// All of it, with bounds in the pixels of the next [`Frame`].
        tree: TreeUpdate,
    },
    /// The app wants another pointer shape.
    Cursor(Cursor),
    /// Text was copied in the app, for the desktop's clipboard.
    Copied(String),
    /// The window is gone; drop its texture.
    Closed(WindowId),
}

#[cfg(test)]
mod tests {
    use super::Frame;

    #[test]
    fn the_backdrop_becomes_transparent_and_the_rest_stays() {
        let mut frame = Frame {
            width: 3,
            height: 1,
            scale: 1.0,
            rgba: vec![30, 40, 50, 255, 200, 210, 220, 255, 30, 40, 50, 255],
        };
        frame.see_through();
        assert_eq!(
            frame.rgba,
            [0, 0, 0, 0, 200, 210, 220, 255, 0, 0, 0, 0],
            "the corner's colour goes, anything else is kept"
        );
    }
}
