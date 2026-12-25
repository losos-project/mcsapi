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
    backend::{input::TabletToolDescriptor, renderer::gles::GlesRenderer},
    delegate_cursor_shape,
    input::{
        Seat,
        pointer::{CursorIcon, CursorImageStatus},
    },
    reexports::wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    utils::{Logical, Point},
    wayland::{cursor_shape::CursorShapeManagerState, tablet_manager::TabletSeatHandler},
};

use self::theme::Image;
use super::Host;
use mcsapi_scene::cursor::Drawn;
use mcsapi_shell::Shell;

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
