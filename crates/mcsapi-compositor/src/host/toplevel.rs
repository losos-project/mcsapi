//! What clients say about their windows beyond title and app ID, passed to
//! the shell as [`WindowHint`]s, plus the system bell and activation.
//!
//! - `xdg_toplevel.set_parent` and `xdg-foreign` (`zxdg_exporter_v2`,
//!   `zxdg_importer_v2`): a dialog's parent, also across clients, which is
//!   how a portal's file chooser names the app window it belongs to.
//! - `xdg_wm_dialog_v1`: whether a dialog is modal.
//! - `xdg_toplevel_icon_manager_v1`: a window's own icon.
//! - `xdg_toplevel_tag_manager_v1`: a stable tag and a description.
//! - The size a window's content is committed at.
//! - `xdg_system_bell_v1`: the bell.
//! - `xdg_activation_v1`: focus requests that carry a token from a user
//!   action. The compositor hands out tokens only to the client that has the
//!   keyboard, and puts one in `XDG_ACTIVATION_TOKEN` for programs it
//!   launches, so a window brings itself forward only when the user just
//!   asked for it.

use std::sync::{Mutex, PoisonError};

use mcsapi::WindowId;
use smithay::{
    delegate_xdg_dialog, delegate_xdg_foreign, delegate_xdg_system_bell,
    reexports::wayland_server::{DisplayHandle, Resource, protocol::wl_surface::WlSurface},
    wayland::{
        compositor::with_states,
        shell::xdg::{
            ToplevelSurface, XdgToplevelSurfaceData,
            dialog::{XdgDialogHandler, XdgDialogState},
        },
        xdg_activation::XdgActivationState,
        xdg_foreign::{XdgForeignHandler, XdgForeignState},
        xdg_system_bell::{XdgSystemBellHandler, XdgSystemBellState},
        xdg_toplevel_icon::XdgToplevelIconManager,
        xdg_toplevel_tag::XdgToplevelTagManager,
    },
};

use self::{
    icon::{icon_of, take_icon_pending},
    tag::tag_of,
};
use super::Host;
use mcsapi_shell::{Shell, WindowHint};

mod activation;
mod icon;
mod tag;

/// The globals and what is waiting on a window to be mapped.
pub(super) struct Toplevels {
    pub(super) activation: XdgActivationState,
    foreign: XdgForeignState,
    _dialog: XdgDialogState,
    _icon: XdgToplevelIconManager,
    _tag: XdgToplevelTagManager,
    _bell: XdgSystemBellState,
    /// Surfaces with a valid activation request that were not mapped yet.
    pending_activation: Vec<WlSurface>,
}

impl Toplevels {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        Self {
            activation: XdgActivationState::new::<Host<S>>(dh),
            foreign: XdgForeignState::new::<Host<S>>(dh),
            _dialog: XdgDialogState::new::<Host<S>>(dh),
            _icon: XdgToplevelIconManager::new::<Host<S>>(dh),
            _tag: XdgToplevelTagManager::new::<Host<S>>(dh),
            _bell: XdgSystemBellState::new::<Host<S>>(dh),
            pending_activation: Vec::new(),
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Tells the shell every hint a newly mapped window already has, and
    /// carries out an activation that arrived before it was mapped.
    pub(super) fn window_mapped(&mut self, id: WindowId, toplevel: &ToplevelSurface) {
        let surface = toplevel.wl_surface();
        let parent = self.parent_of(toplevel);
        if parent.is_some() {
            self.shell.window_hint(id, WindowHint::Parent(parent));
        }
        if is_modal(surface) {
            self.shell.window_hint(id, WindowHint::Modal(true));
        }
        let (tag, description) = tag_of(surface);
        if let Some(tag) = tag {
            self.shell.window_hint(id, WindowHint::Tag(tag));
        }
        if let Some(description) = description {
            self.shell
                .window_hint(id, WindowHint::Description(description));
        }
        // The icon is read as it stands now, so the commit that mapped the
        // window does not report it again.
        take_icon_pending(surface);
        if let Some(icon) = icon_of(surface) {
            self.shell.window_hint(id, WindowHint::Icon(icon));
        }
        self.fullscreen_asked_early(id, surface);
        self.hint_menus(id);
        self.hint_bus_menu(id, surface);
        let pending = &mut self.toplevels.pending_activation;
        pending.retain(Resource::is_alive);
        if let Some(i) = pending.iter().position(|s| s == surface) {
            pending.swap_remove(i);
            self.shell.activate(id);
        }
    }

    /// The window `toplevel`'s parent surface belongs to, if it is mapped.
    pub(super) fn parent_of(&self, toplevel: &ToplevelSurface) -> Option<WindowId> {
        let parent = toplevel.parent()?;
        self.wayland_window_of(&parent).map(|(id, _)| id)
    }

    pub(super) fn parent_changed(&mut self, toplevel: &ToplevelSurface) {
        if let Some((id, _)) = self.wayland_window_of(toplevel.wl_surface()) {
            let parent = self.parent_of(toplevel);
            self.shell.window_hint(id, WindowHint::Parent(parent));
        }
    }

    /// After a commit: the shell hears of the size the window's content
    /// now has when it differs from the last one it heard of.
    pub(super) fn size_committed(&mut self, surface: &WlSurface) {
        let Some((id, window)) = self.wayland_window_of(surface) else {
            return;
        };
        let size = window.geometry().size;
        let size = (size.w, size.h);
        if size.0 <= 0 || size.1 <= 0 {
            return;
        }
        let changed = with_states(surface, |states| {
            let last = states
                .data_map
                .get_or_insert_threadsafe(CommittedSize::default);
            let mut last = last.0.lock().unwrap_or_else(PoisonError::into_inner);
            last.replace(size) != Some(size)
        });
        if changed {
            self.shell.window_hint(id, WindowHint::Size(size));
        }
    }
}

fn is_modal(surface: &WlSurface) -> bool {
    with_states(surface, |states| {
        states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|d| d.lock().ok())
            .is_some_and(|d| d.modal)
    })
}

/// The content size last told to the shell.
#[derive(Default)]
struct CommittedSize(Mutex<Option<(i32, i32)>>);

impl<S: Shell + 'static> XdgDialogHandler for Host<S> {
    fn modal_changed(&mut self, toplevel: ToplevelSurface, is_modal: bool) {
        if let Some((id, _)) = self.wayland_window_of(toplevel.wl_surface()) {
            self.shell.window_hint(id, WindowHint::Modal(is_modal));
        }
    }
}

impl<S: Shell + 'static> XdgSystemBellHandler for Host<S> {
    fn ring(&mut self, surface: Option<WlSurface>) {
        let window = surface.and_then(|s| self.wayland_window_of(&s).map(|(id, _)| id));
        self.shell.bell(window);
    }
}

impl<S: Shell + 'static> XdgForeignHandler for Host<S> {
    fn xdg_foreign_state(&mut self) -> &mut XdgForeignState {
        &mut self.toplevels.foreign
    }
}

delegate_xdg_dialog!(@<S: Shell + 'static> Host<S>);
delegate_xdg_system_bell!(@<S: Shell + 'static> Host<S>);
delegate_xdg_foreign!(@<S: Shell + 'static> Host<S>);
