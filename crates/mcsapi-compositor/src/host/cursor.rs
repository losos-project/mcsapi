//! The pointer's image: what the client under it asked for (a surface of
//! its own, a named shape through `wp_cursor_shape_manager_v1`, or none),
//! or the arrow over the chrome. Named
//! shapes come from the XCursor theme in `XCURSOR_THEME` at
//! `XCURSOR_SIZE` (Adwaita-style `default` and 24 when unset), animated
//! where the theme animates them; without a theme, or for a shape it lacks,
//! the compositor paints its own arrow.

use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

use smithay::{
    backend::{
        input::TabletToolDescriptor,
        renderer::{
            element::surface::WaylandSurfaceRenderElement,
            gles::{GlesRenderer, GlesTexture},
        },
    },
    delegate_cursor_shape,
    input::{
        Seat,
        pointer::{CursorIcon, CursorImageStatus},
    },
    reexports::wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    utils::{Logical, Physical, Point, Rectangle, Scale, Size},
    wayland::{cursor_shape::CursorShapeManagerState, tablet_manager::TabletSeatHandler},
};

use self::theme::Image;
use super::Host;
use crate::Shell;

mod surface;
mod theme;

pub(super) struct Cursors {
    _shape: CursorShapeManagerState,
    /// What the client under the pointer last asked for.
    pub(super) client: CursorImageStatus,
    theme: xcursor::CursorTheme,
    size: u32,
    /// Loaded shapes; `None` for one the theme lacks.
    images: HashMap<CursorIcon, Option<Vec<Image>>>,
}

/// What [`Host::draw`] puts at the pointer.
pub(crate) enum Drawn {
    /// Nothing: the client hid it.
    Hidden,
    /// The compositor's own arrow (see `paint_cursor`).
    Painted,
    /// A client's cursor surface, drawn as its render elements.
    Surface(Vec<WaylandSurfaceRenderElement<GlesRenderer>>),
    /// A themed image, its top-left corner at `at`.
    Image {
        texture: GlesTexture,
        at: Point<i32, Physical>,
        size: Size<i32, Physical>,
        /// The shape and the frame of its animation, so a frame that moves
        /// nothing else can tell whether the image changed.
        id: u64,
    },
}

impl Drawn {
    /// Where on screen it is drawn, if it is drawn over the scene rather
    /// than in it; `None` when hidden or painted by the host.
    pub(super) fn area(&self) -> Option<Rectangle<i32, Physical>> {
        match self {
            Self::Hidden | Self::Painted => None,
            Self::Surface(elements) => {
                use smithay::backend::renderer::element::Element as _;
                elements
                    .iter()
                    .map(|e| e.geometry(Scale::from(1.0)))
                    .reduce(|a, b| a.merge(b))
            }
            Self::Image { at, size, .. } => Some(Rectangle::new(*at, *size)),
        }
    }

    /// What it shows: the same where only its position changed.
    pub(super) fn id(&self) -> u64 {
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

impl Cursors {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        let theme = std::env::var("XCURSOR_THEME").unwrap_or_else(|_| "default".into());
        let size = std::env::var("XCURSOR_SIZE")
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|&s: &u32| s > 0)
            .unwrap_or(24);
        Self {
            _shape: CursorShapeManagerState::new::<Host<S>>(dh),
            client: CursorImageStatus::default_named(),
            theme: xcursor::CursorTheme::load(&theme),
            size,
            images: HashMap::new(),
        }
    }

    /// The client's cursor surface, if it set one, for frame callbacks.
    pub(super) fn surface(&self) -> Option<&WlSurface> {
        match &self.client {
            CursorImageStatus::Surface(surface) => Some(surface),
            _ => None,
        }
    }

    /// Decides what to draw at `pointer`: the client's wish while a client
    /// has the pointer, unless it is no size for a cursor, else the arrow.
    pub(super) fn drawn(
        &mut self,
        renderer: &mut GlesRenderer,
        on_client: bool,
        pointer: Point<f64, Logical>,
        elapsed: Duration,
    ) -> Drawn {
        let icon = if on_client {
            match &self.client {
                CursorImageStatus::Hidden => return Drawn::Hidden,
                CursorImageStatus::Named(icon) => *icon,
                CursorImageStatus::Surface(surface) => {
                    match Drawn::surface(renderer, surface, pointer.to_i32_round()) {
                        Some(drawn) => return drawn,
                        None => CursorIcon::Default,
                    }
                }
            }
        } else {
            CursorIcon::Default
        };
        match self.image(renderer, icon, elapsed) {
            Some((texture, hotspot, size, index)) => Drawn::Image {
                texture,
                at: (pointer.to_i32_round() - hotspot).to_physical(1),
                size: size.to_physical(1),
                id: {
                    let mut hasher = DefaultHasher::new();
                    (icon, index).hash(&mut hasher);
                    hasher.finish()
                },
            },
            None => Drawn::Painted,
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    pub(super) fn set_cursor(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        self.cursors.client = image;
    }
}

/// A pen over a client may carry its own image, as the pointer does.
impl<S: Shell + 'static> TabletSeatHandler for Host<S> {
    fn tablet_tool_image(&mut self, _tool: &TabletToolDescriptor, image: CursorImageStatus) {
        self.cursors.client = image;
    }
}

delegate_cursor_shape!(@<S: Shell + 'static> Host<S>);
