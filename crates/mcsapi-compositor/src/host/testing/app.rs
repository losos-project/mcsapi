//! The app: requests written as the wire protocol has them, so it can ask
//! for what no toolkit would.

use std::{collections::HashMap, os::unix::net::UnixStream};

use super::Session;

mod wire;

use wire::Arg::{Id, Number};
use wire::DISPLAY;

/// A window or popup of the app.
#[derive(Clone, Copy)]
pub(in super::super) struct Shown {
    pub(in super::super) surface: u32,
    xdg: u32,
}

pub(in super::super) struct App {
    socket: UnixStream,
    last_id: u32,
    registry: u32,
    /// Each global's name in the registry, and once bound the object.
    globals: HashMap<String, (u32, Option<u32>)>,
    /// The last configure of each `xdg_surface`.
    configures: HashMap<u32, i32>,
}

impl App {
    pub(super) fn connect(socket: UnixStream, session: &mut Session) -> Self {
        socket.set_nonblocking(true).unwrap();
        let mut app = Self {
            socket,
            last_id: DISPLAY,
            registry: 0,
            globals: HashMap::new(),
            configures: HashMap::new(),
        };
        app.registry = app.make(DISPLAY, 1, &[]);
        app.turn(session);
        app
    }

    /// Shows a window as large as `size`, whatever it is configured to.
    pub(in super::super) fn window(&mut self, session: &mut Session, size: (i32, i32)) -> Shown {
        let shown = self.xdg_surface();
        self.make(shown.xdg, 1, &[]);
        self.show(session, shown, size);
        shown
    }

    /// Shows a popup of `parent` with its corner at `at` in it.
    pub(in super::super) fn popup(
        &mut self,
        session: &mut Session,
        parent: Shown,
        at: (i32, i32),
        size: (i32, i32),
    ) {
        let base = self.global("xdg_wm_base");
        let positioner = self.make(base, 1, &[]);
        self.send(positioner, 1, &[Number(size.0), Number(size.1)]);
        let anchor = [Number(at.0), Number(at.1), Number(1), Number(1)];
        self.send(positioner, 2, &anchor);
        // From the anchor's top left corner, to the bottom right.
        self.send(positioner, 3, &[Number(5)]);
        self.send(positioner, 4, &[Number(8)]);
        let shown = self.xdg_surface();
        self.make(shown.xdg, 2, &[Id(parent.xdg), Id(positioner)]);
        self.show(session, shown, size);
    }

    /// Shows a subsurface of `parent` with its corner at `at` in it.
    pub(in super::super) fn subsurface(
        &mut self,
        session: &mut Session,
        parent: Shown,
        at: (i32, i32),
        size: (i32, i32),
    ) {
        let surface = self.surface();
        let compositor = self.global("wl_subcompositor");
        let role = self.make(compositor, 1, &[Id(surface), Id(parent.surface)]);
        self.send(role, 1, &[Number(at.0), Number(at.1)]);
        self.fill(surface, size);
        self.send(parent.surface, 6, &[]);
        self.turn(session);
    }

    /// Asks for the shell's shortcuts for `window`.
    pub(in super::super) fn inhibit_shortcuts(&mut self, session: &mut Session, window: Shown) {
        let manager = self.global("zwp_keyboard_shortcuts_inhibit_manager_v1");
        let seat = self.global("wl_seat");
        self.make(manager, 1, &[Id(window.surface), Id(seat)]);
        self.turn(session);
    }

    fn surface(&mut self) -> u32 {
        let compositor = self.global("wl_compositor");
        self.make(compositor, 0, &[])
    }

    fn xdg_surface(&mut self) -> Shown {
        let surface = self.surface();
        let base = self.global("xdg_wm_base");
        let xdg = self.make(base, 2, &[Id(surface)]);
        self.configures.insert(xdg, 0);
        Shown { surface, xdg }
    }

    /// Commits without a buffer, answers the configure, then fills it.
    fn show(&mut self, session: &mut Session, shown: Shown, size: (i32, i32)) {
        self.send(shown.surface, 6, &[]);
        self.turn(session);
        self.send(shown.xdg, 4, &[Number(self.configures[&shown.xdg])]);
        self.fill(shown.surface, size);
        self.turn(session);
    }

    /// Commits one pixel stretched to `size`.
    fn fill(&mut self, surface: u32, size: (i32, i32)) {
        let pixels = self.global("wp_single_pixel_buffer_manager_v1");
        let opaque = [Number(-1), Number(-1), Number(-1), Number(-1)];
        let buffer = self.make(pixels, 1, &opaque);
        let viewporter = self.global("wp_viewporter");
        let viewport = self.make(viewporter, 1, &[Id(surface)]);
        self.send(viewport, 2, &[Number(size.0), Number(size.1)]);
        self.send(surface, 1, &[Id(buffer), Number(0), Number(0)]);
        self.send(surface, 6, &[]);
    }
}
