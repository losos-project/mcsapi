//! What is drawn at the pointer.

use std::hash::{DefaultHasher, Hash, Hasher};

use smithay::{
    backend::renderer::{
        element::surface::WaylandSurfaceRenderElement,
        gles::{GlesRenderer, GlesTexture},
    },
    utils::{Physical, Point, Rectangle, Scale, Size},
};

mod surface;

/// What the host puts at the pointer.
pub enum Drawn {
    /// Nothing: the client hid it.
    Hidden,
    /// The compositor's own arrow (see `paint_cursor`).
    Painted,
    /// A client's cursor surface, drawn as its render elements.
    Surface(Vec<WaylandSurfaceRenderElement<GlesRenderer>>),
    /// A themed image, its top-left corner at `at`.
    Image {
        /// The image.
        texture: GlesTexture,
        /// Where on screen.
        at: Point<i32, Physical>,
        /// How large it is drawn.
        size: Size<i32, Physical>,
        /// The shape and the frame of its animation, so a frame that moves
        /// nothing else can tell whether the image changed.
        id: u64,
    },
}

impl Drawn {
    /// Where on screen it is drawn, if it is drawn over the scene rather
    /// than in it; `None` when hidden or painted by the host.
    #[must_use]
    pub fn area(&self) -> Option<Rectangle<i32, Physical>> {
        match self {
            Self::Hidden | Self::Painted => None,
            Self::Surface(elements) => {
                use smithay::backend::renderer::element::Element as _;
                elements
                    .iter()
                    .map(|e| e.geometry(Scale::from(1.0)))
                    .reduce(mcsapi::Rectangle::merge)
            }
            Self::Image { at, size, .. } => Some(Rectangle::new(*at, *size)),
        }
    }

    /// The client buffers it is drawn from, to hold until the frame is on
    /// screen.
    #[must_use]
    pub fn into_elements(self) -> Vec<WaylandSurfaceRenderElement<GlesRenderer>> {
        match self {
            Self::Surface(elements) => elements,
            Self::Hidden | Self::Painted | Self::Image { .. } => Vec::new(),
        }
    }

    /// What it shows: the same where only its position changed.
    #[must_use]
    pub fn id(&self) -> u64 {
        match self {
            Self::Hidden => 0,
            Self::Painted => 1,
            Self::Surface(elements) => {
                let mut hasher = DefaultHasher::new();
                for e in elements {
                    use smithay::backend::renderer::element::Element as _;
                    e.id().hash(&mut hasher);
                    format!("{:?}", e.current_commit()).hash(&mut hasher);
                }
                hasher.finish()
            }
            Self::Image { id, .. } => *id,
        }
    }
}
