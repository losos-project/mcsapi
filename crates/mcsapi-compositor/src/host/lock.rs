//! `ext_session_lock_v1`: a screen locker (swaylock, hyprlock, gtklock)
//! hides the session behind surfaces of its own, one on each display, until the user
//! authenticates.
//!
//! From the lock request on, frames show only the locker's surfaces (or the
//! clear colour where it has none), drawn over everything else, and the
//! locker is told the session is locked once such a frame has been drawn.
//! Every key and pointer event goes to the locker: the shell's shortcuts,
//! gestures and chrome see none, though Ctrl+Alt+F1–F12 still switch VTs on
//! the bare seat. A locker that dies without unlocking leaves the session
//! locked, as the protocol requires; a new locker can take over and unlock.

use std::time::Duration;

use mcsapi::Geometry;
use smithay::{
    backend::renderer::{
        element::{
            Kind, surface::WaylandSurfaceRenderElement, surface::render_elements_from_surface_tree,
        },
        gles::GlesRenderer,
    },
    delegate_session_lock,
    desktop::{
        WindowSurfaceType,
        utils::{send_frames_surface_tree, under_from_surface_tree},
    },
    output::Output,
    reexports::wayland_server::{
        DisplayHandle,
        protocol::{wl_output::WlOutput, wl_surface::WlSurface},
    },
    utils::{Logical, Point, Scale},
    wayland::session_lock::{
        LockSurface, SessionLockHandler, SessionLockManagerState, SessionLocker,
    },
};

use super::{Host, bounds::Bounds, security::unsandboxed};
use mcsapi_shell::Shell;

mod cover;

/// The locker's surface for one display.
struct Cover {
    output: Output,
    /// What of the screen the display shows; `None` while it is unplugged.
    area: Option<Geometry>,
    surface: LockSurface,
}

pub(super) struct Lock {
    state: SessionLockManagerState,
    /// From the lock request until the unlock.
    pub(super) locked: bool,
    /// The locker's confirmation, sent once a frame without the session is
    /// on screen.
    confirm: Option<SessionLocker>,
    /// One for each display.
    surfaces: Vec<Cover>,
}

impl Lock {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        Self {
            state: SessionLockManagerState::new::<Host<S>, _>(dh, unsandboxed),
            locked: false,
            confirm: None,
            surfaces: Vec::new(),
        }
    }

    /// The locker's surfaces and where they are, while the session is
    /// locked.
    fn shown(&self) -> impl Iterator<Item = (&Cover, Geometry)> {
        let covers = self.surfaces.iter().filter(|_| self.locked);
        covers.filter_map(|cover| Some((cover, cover.area?)))
    }

    /// The locker's surfaces, locked or not.
    pub(super) fn mapped(&self) -> impl Iterator<Item = &WlSurface> {
        self.surfaces.iter().map(|cover| cover.surface.wl_surface())
    }

    /// The locker's surface under `pointer`.
    pub(super) fn surface_under(
        &self,
        pointer: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        let (cover, area) = self
            .shown()
            .find(|(_, area)| Bounds(*area).contains(pointer))?;
        let surface = cover.surface.wl_surface();
        under_from_surface_tree(surface, pointer, area.loc, WindowSurfaceType::ALL)
            .map(|(surface, at)| (surface, at.to_f64()))
    }

    /// The surface the keyboard belongs to while locked: the one on the
    /// display with the pointer.
    pub(super) fn keyboard(&self, pointer: Point<f64, Logical>) -> Option<WlSurface> {
        let here = self
            .shown()
            .find(|(_, area)| Bounds(*area).contains(pointer));
        let (cover, _) = here.or_else(|| self.shown().next())?;
        Some(cover.surface.wl_surface().clone())
    }

    /// What to draw over the session while locked.
    pub(super) fn elements(
        &self,
        renderer: &mut GlesRenderer,
    ) -> Vec<WaylandSurfaceRenderElement<GlesRenderer>> {
        self.shown()
            .flat_map(|(cover, area)| {
                render_elements_from_surface_tree(
                    renderer,
                    cover.surface.wl_surface(),
                    area.loc.to_physical(1),
                    Scale::from(1.0),
                    1.0,
                    Kind::Unspecified,
                )
            })
            .collect()
    }

    /// A frame without the session is on screen: tells the locker.
    pub(super) fn drawn(&mut self) {
        if let Some(confirm) = self.confirm.take() {
            confirm.lock();
        }
    }

    pub(super) fn send_frames(&self, output: &Output, now: Duration) {
        for (cover, _) in self.shown() {
            let surface = cover.surface.wl_surface();
            send_frames_surface_tree(surface, output, now, Some(Duration::ZERO), |_, _| {
                Some(output.clone())
            });
        }
    }
}

impl<S: Shell + 'static> SessionLockHandler for Host<S> {
    fn lock_state(&mut self) -> &mut SessionLockManagerState {
        &mut self.lock.state
    }

    fn lock(&mut self, confirmation: SessionLocker) {
        let was = self.lock.locked;
        self.lock.locked = true;
        self.redraw.dirty = true;
        self.lock.confirm = Some(confirmation);
        // A press that started before the lock must not finish on what is
        // now hidden.
        if self.routing.route.is_some() {
            self.cancel_pointer_route();
        }
        self.enhanced_assistance_hidden();
        if !was {
            self.shell.session_locked(true);
        }
        self.sync();
    }

    fn unlock(&mut self) {
        self.lock.locked = false;
        self.redraw.dirty = true;
        self.lock.confirm = None;
        self.lock.surfaces.clear();
        self.shell.session_locked(false);
        self.sync();
    }

    fn new_surface(&mut self, surface: LockSurface, output: WlOutput) {
        let output = Output::from_resource(&output).unwrap_or_else(|| self.output.clone());
        let mut cover = Cover {
            area: None,
            output,
            surface,
        };
        cover.place(self.displays_area(&cover.output));
        self.lock.surfaces.retain(|c| c.output != cover.output);
        self.lock.surfaces.push(cover);
        self.sync();
    }
}

delegate_session_lock!(@<S: Shell + 'static> Host<S>);
