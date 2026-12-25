//! Window lists for taskbars, docks and window switchers outside the shell:
//!
//! - `ext_foreign_toplevel_list_v1`: each window's title and app ID.
//! - `zwlr_foreign_toplevel_manager_v1`: the same plus parent, whether the
//!   window is focused or maximized, and requests to focus, close, maximize
//!   or minimize it (waybar's taskbar, rofi's window mode). Focusing goes
//!   through `Shell::activate`, maximizing and minimizing through
//!   `Shell::client_request`, as if the window had asked; restoring a
//!   minimized window focuses it. Minimized and fullscreen are not reported,
//!   since the shell does not say which of its unplaced windows are
//!   minimized.
//!
//! Both list every window, so sandboxed clients do not see them.

use std::collections::HashMap;

use mcsapi::WindowId;
use smithay::{
    delegate_foreign_toplevel_list,
    desktop::Window,
    reexports::{
        wayland_protocols_wlr::foreign_toplevel::v1::server::{
            zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
            zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
        },
        wayland_server::DisplayHandle,
    },
    wayland::{
        compositor::with_states,
        foreign_toplevel_list::{
            ForeignToplevelHandle, ForeignToplevelListHandler, ForeignToplevelListState,
        },
        shell::xdg::XdgToplevelSurfaceData,
    },
};

use super::{Host, security::unsandboxed};
use crate::Shell;

mod update;
mod wlr;

/// What the lists were last told about a window.
#[derive(Clone, Default, PartialEq)]
struct Info {
    title: String,
    app_id: String,
    parent: Option<WindowId>,
    activated: bool,
    maximized: bool,
}

struct Entry {
    info: Info,
    ext: ForeignToplevelHandle,
    /// One per bound wlr manager.
    wlr: Vec<ZwlrForeignToplevelHandleV1>,
}

pub(super) struct Foreign {
    list: ForeignToplevelListState,
    managers: Vec<ZwlrForeignToplevelManagerV1>,
    windows: HashMap<WindowId, Entry>,
}

impl Foreign {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        dh.create_global::<Host<S>, ZwlrForeignToplevelManagerV1, ()>(3, ());
        Self {
            list: ForeignToplevelListState::new_with_filter::<Host<S>>(dh, unsandboxed),
            managers: Vec::new(),
            windows: HashMap::new(),
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// A window's title and app ID, as its client reports them.
    pub(super) fn names(window: &Window) -> (String, String) {
        window
            .toplevel()
            .map(|t| {
                with_states(t.wl_surface(), |states| {
                    states
                        .data_map
                        .get::<XdgToplevelSurfaceData>()
                        .and_then(|d| d.lock().ok())
                        .map(|d| {
                            (
                                d.title.clone().unwrap_or_default(),
                                d.app_id.clone().unwrap_or_default(),
                            )
                        })
                        .unwrap_or_default()
                })
            })
            .unwrap_or_default()
    }
}

impl<S: Shell + 'static> Host<S> {
    /// The window an `ext_foreign_toplevel_list_v1` handle stands for.
    pub(super) fn foreign_window(&self, identifier: &str) -> Option<WindowId> {
        self.foreign
            .windows
            .iter()
            .find(|(_, entry)| entry.ext.identifier() == identifier)
            .map(|(&id, _)| id)
    }
}

impl<S: Shell + 'static> ForeignToplevelListHandler for Host<S> {
    fn foreign_toplevel_list_state(&mut self) -> &mut ForeignToplevelListState {
        &mut self.foreign.list
    }
}

delegate_foreign_toplevel_list!(@<S: Shell + 'static> Host<S>);
