//! A window the app opened, drawn offscreen.

mod access;
mod callbacks;
mod handle;
mod host;
mod platform_window;
mod pointer;
mod see_through;
mod surface;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Modifiers, Pixels, PlatformAtlas, PlatformDisplay, PlatformInputHandler, Size,
    WindowBackgroundAppearance, accesskit::TreeUpdate,
};

use crate::link::Link;
use crate::{Event, Popup, WindowId};
use callbacks::Callbacks;
use pointer::Pointer;
pub(crate) use surface::Surface;

pub(crate) use handle::OffscreenWindow;

/// Size and scale of a window.
#[derive(Clone, Copy)]
pub(crate) struct Geometry {
    size: Size<Pixels>,
    scale: f32,
}

/// Whether the window has asked for a frame, and whether it must redraw
/// everything.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    No,
    Frame,
    Everything,
}

/// A window's state, shared between GPUI's handle on it and the compositor's
/// requests.
pub(crate) struct WindowState {
    id: WindowId,
    link: Link,
    display: Rc<dyn PlatformDisplay>,
    surface: RefCell<Surface>,
    atlas: Arc<dyn PlatformAtlas>,
    geometry: Cell<Geometry>,
    pointer: RefCell<Pointer>,
    modifiers: Cell<Modifiers>,
    title: RefCell<String>,
    handler: RefCell<Option<PlatformInputHandler>>,
    callbacks: Callbacks,
    wanted: Cell<Wanted>,
    /// The app resized the window, and hears of it at the next vblank.
    resized: Cell<bool>,
    active: Cell<bool>,
    hovered: Cell<bool>,
    fullscreen: Cell<bool>,
    background: Cell<WindowBackgroundAppearance>,
    /// What the compositor was last told is in it.
    described: RefCell<Option<TreeUpdate>>,
}

impl WindowState {
    /// Opens a window and tells the compositor.
    pub(crate) fn open(
        id: WindowId,
        link: Link,
        display: Rc<dyn PlatformDisplay>,
        size: Size<Pixels>,
        title: String,
        popup: Option<Popup>,
    ) -> anyhow::Result<Rc<Self>> {
        let surface = Surface::new()?;
        let atlas = surface.atlas();
        let state = Rc::new(Self {
            id,
            link,
            display,
            surface: RefCell::new(surface),
            atlas,
            geometry: Cell::new(Geometry { size, scale: 1.0 }),
            pointer: RefCell::default(),
            modifiers: Cell::default(),
            title: RefCell::new(title.clone()),
            handler: RefCell::default(),
            callbacks: Callbacks::default(),
            wanted: Cell::new(Wanted::No),
            resized: Cell::new(false),
            active: Cell::new(false),
            hovered: Cell::new(false),
            fullscreen: Cell::new(false),
            background: Cell::new(WindowBackgroundAppearance::Opaque),
            described: RefCell::default(),
        });
        state.link.emit(Event::Opened {
            window: id,
            title,
            width: size.width.into(),
            height: size.height.into(),
            scale: 1.0,
            popup,
        });
        Ok(state)
    }

    /// Asks the compositor for a vblank, once until it is answered.
    fn want_frame(&self, everything: bool) {
        let wanted = if everything {
            Wanted::Everything
        } else {
            Wanted::Frame
        };
        if self.wanted.get() == Wanted::No {
            self.link.emit(Event::FrameWanted(self.id));
        }
        if self.wanted.get() != Wanted::Everything {
            self.wanted.set(wanted);
        }
    }
}
