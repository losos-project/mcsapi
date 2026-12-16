//! Where a popup window goes, worked out from how the app anchored it.

use gpui::{
    Bounds, Pixels, Size,
    popup::{PopupAnchor, PopupGravity, PopupOptions},
};

use crate::WindowId;

/// A window the app anchored to another, like a menu under a button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Popup {
    /// The window it hangs from.
    pub parent: WindowId,
    /// Its left edge, in logical pixels from the parent's left edge.
    pub x: f32,
    /// Its top edge, in logical pixels from the parent's top edge.
    pub y: f32,
    /// A menu's grab: the compositor closes it when the pointer presses
    /// anywhere outside it.
    pub grab: bool,
}

impl Popup {
    /// Places a popup of `size` as `options` ask: at the anchor point of the
    /// anchor rectangle, extending in the gravity's direction, then moved by
    /// the offset. The constraint adjustment is not applied, since the output
    /// belongs to the compositor: it slides or flips what runs off.
    pub(crate) fn placed(options: &PopupOptions, size: Size<Pixels>) -> Self {
        let (ax, ay) = Self::anchor(options.anchor, options.anchor_rect);
        let (w, h) = (f32::from(size.width), f32::from(size.height));
        let (dx, dy) = match options.gravity {
            PopupGravity::Center => (-w / 2.0, -h / 2.0),
            PopupGravity::Top => (-w / 2.0, -h),
            PopupGravity::Bottom => (-w / 2.0, 0.0),
            PopupGravity::Left => (-w, -h / 2.0),
            PopupGravity::Right => (0.0, -h / 2.0),
            PopupGravity::TopLeft => (-w, -h),
            PopupGravity::BottomLeft => (-w, 0.0),
            PopupGravity::TopRight => (0.0, -h),
            PopupGravity::BottomRight => (0.0, 0.0),
        };
        Self {
            parent: WindowId(options.parent.window_id().as_u64()),
            x: ax + dx + f32::from(options.offset.x),
            y: ay + dy + f32::from(options.offset.y),
            grab: options.grab,
        }
    }

    fn anchor(anchor: PopupAnchor, rect: Bounds<Pixels>) -> (f32, f32) {
        let (left, top) = (f32::from(rect.origin.x), f32::from(rect.origin.y));
        let (w, h) = (f32::from(rect.size.width), f32::from(rect.size.height));
        match anchor {
            PopupAnchor::Center => (left + w / 2.0, top + h / 2.0),
            PopupAnchor::Top => (left + w / 2.0, top),
            PopupAnchor::Bottom => (left + w / 2.0, top + h),
            PopupAnchor::Left => (left, top + h / 2.0),
            PopupAnchor::Right => (left + w, top + h / 2.0),
            PopupAnchor::TopLeft => (left, top),
            PopupAnchor::BottomLeft => (left, top + h),
            PopupAnchor::TopRight => (left + w, top),
            PopupAnchor::BottomRight => (left + w, top + h),
        }
    }
}
