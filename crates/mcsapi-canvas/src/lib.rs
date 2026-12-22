//! What a compositor's chrome is painted on.
//!
//! GPUI draws what has text and buttons, in windows of its own. What is
//! left is the paint around their pictures: fills, borders, shadows, the
//! wallpaper, rings that trace themselves in. A [`Canvas`] takes that, frame
//! by frame, and says where the pointer is among it.
//!
//! [`Canvas::run`] is one frame. Inside it, [`Canvas::painter`] adds shapes
//! to a layer ([`Order`]) and [`Canvas::sense`] asks whether the pointer is
//! on something. What comes out is a list of shapes, bottom to top, that
//! [`Drawn::meshes`] turns into triangles for the graphics card. Nothing here
//! draws them, so all of it can be tested without one.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod access;
mod canvas;
mod color;
mod drawn;
mod geometry;
mod id;
mod input;
mod memory;
mod paint;
mod sense;
mod texture;
mod theme;

pub use accesskit;
pub use canvas::Canvas;
pub use color::Color32;
pub use drawn::Drawn;
pub use geometry::{Align2, Pos2, Rect, Vec2};
pub use id::Id;
pub use input::{Button, Event, Frame, Input};
pub use paint::{
    Clipped, FrameShape, Mesh, Order, Painter, Radii, RectShape, Shadow, Shape, Stroke, StrokeKind,
    Vertex,
};
pub use sense::Touch;
pub use texture::{Filter, Image, TextureChange, TextureHandle, TextureId};
pub use theme::Theme;
