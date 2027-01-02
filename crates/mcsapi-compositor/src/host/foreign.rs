//! The windows, for taskbars, docks and window switchers outside the shell.

use std::collections::HashMap;

use mcsapi::WindowId;
use mcsapi_protocols::foreign::{Ask, Foreign, ForeignHandler, HandleData, Info};
use mcsapi_shell::{ClientRequest, Shell};
use smithay::{
    delegate_foreign_toplevel_list,
    desktop::Window,
    reexports::{
        wayland_protocols_wlr::foreign_toplevel::v1::server::{
            zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
            zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
        },
        wayland_server::{delegate_dispatch, delegate_global_dispatch},
    },
    wayland::{
        compositor::with_states,
        foreign_toplevel_list::{ForeignToplevelListHandler, ForeignToplevelListState},
        shell::xdg::XdgToplevelSurfaceData,
    },
};

use super::Host;

impl<S: Shell + 'static> Host<S> {
    /// A window's title and app ID, as its client reports them.
    pub(super) fn names(window: &Window) -> (String, String) {
        window.toplevel().map_or_default(|t| {
            with_states(t.wl_surface(), |states| {
                states
                    .data_map
                    .get::<XdgToplevelSurfaceData>()
                    .and_then(|d| d.lock().ok())
                    .map_or_default(|d| {
                        (
                            d.title.clone().unwrap_or_default(),
                            d.app_id.clone().unwrap_or_default(),
                        )
                    })
            })
        })
    }
}

impl<S: Shell + 'static> ForeignHandler for Host<S> {
    fn foreign(&mut self) -> &mut Foreign {
        &mut self.foreign
    }

    fn listed_windows(&self) -> HashMap<WindowId, Info> {
        let placements = self.shell.placements();
        let focused = self.shell.focused();
        self.windows
            .iter()
            .map(|(&id, window)| {
                let (title, app_id) = Self::names(window);
                let parent = window.toplevel().and_then(|t| self.parent_of(t));
                let info = Info {
                    title,
                    app_id,
                    parent,
                    activated: focused == Some(id),
                    extent: placements
                        .iter()
                        .find(|p| p.window == id)
                        .map_or_default(|p| p.extent),
                };
                (id, info)
            })
            .collect()
    }

    fn asked(&mut self, window: WindowId, ask: Ask) {
        if !self.windows.contains_key(&window) {
            return;
        }
        match ask {
            Ask::Activate => self.shell.activate(window),
            Ask::Close => self.close(window),
            Ask::Maximize => self.shell.client_request(window, ClientRequest::Maximize),
            Ask::Minimize => self.shell.client_request(window, ClientRequest::Minimize),
            Ask::Fullscreen(on) => {
                self.shell
                    .client_request(window, ClientRequest::Fullscreen(on));
            }
        }
        self.sync();
    }
}

impl<S: Shell + 'static> ForeignToplevelListHandler for Host<S> {
    fn foreign_toplevel_list_state(&mut self) -> &mut ForeignToplevelListState {
        self.foreign.list()
    }
}

delegate_foreign_toplevel_list!(@<S: Shell + 'static> Host<S>);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrForeignToplevelManagerV1: ()] => Foreign);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrForeignToplevelManagerV1: ()] => Foreign);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrForeignToplevelHandleV1: HandleData] => Foreign);
