//! Shapes, what paints them, and the triangles they become.

mod fill;
mod mesh;
mod outline;
mod painter;
mod shape;
mod stroke;
mod tessellate;

pub use mesh::{Mesh, Vertex};
pub use painter::{Order, Painter};
pub use shape::{Clipped, FrameShape, Radii, RectShape, Shadow, Shape};
pub use stroke::{Stroke, StrokeKind};
