//! A taskbar's handle on one window, and what it is told about it.

use super::super::ForeignHandler;
use mcsapi_shell::Extent;
use std::sync::atomic::{AtomicBool, Ordering};

use mcsapi::WindowId;
use smithay::{
    output::Output,
    reexports::{
        wayland_protocols_wlr::foreign_toplevel::v1::server::{
            zwlr_foreign_toplevel_handle_v1::{State, ZwlrForeignToplevelHandleV1},
            zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
        },
        wayland_server::{DisplayHandle, Resource, backend::ClientId},
    },
};

use super::super::{Foreign, Info};

/// The user data of a wlr handle.
pub struct HandleData {
    pub(in crate::foreign) window: WindowId,
    /// Whether its first batch of events went out.
    pub announced: AtomicBool,
}

impl Foreign {
    /// The handle `client` has for `window`.
    fn handle_for(
        &self,
        window: WindowId,
        client: &ClientId,
    ) -> Option<&ZwlrForeignToplevelHandleV1> {
        self.windows
            .get(&window)?
            .wlr
            .iter()
            .find(|h| h.client().is_some_and(|c| &c.id() == client))
    }

    /// Sends what `handle` does not know yet about its window, then `done`.
    pub fn send(
        &self,
        output: &Output,
        handle: &ZwlrForeignToplevelHandleV1,
        info: &Info,
        old: Option<&Info>,
    ) {
        let Some(data) = handle.data::<HandleData>() else {
            return;
        };
        let first = !data.announced.swap(true, Ordering::Relaxed);
        let old = if first { None } else { old };
        if first && let Some(client) = handle.client() {
            for wl_output in output.client_outputs(&client) {
                handle.output_enter(&wl_output);
            }
        }
        if old.is_none_or(|o| o.title != info.title) {
            handle.title(info.title.clone());
        }
        if old.is_none_or(|o| o.app_id != info.app_id) {
            handle.app_id(info.app_id.clone());
        }
        if old.is_none_or(|o| (o.activated, o.extent) != (info.activated, info.extent)) {
            let mut state = Vec::new();
            let fullscreen = info.extent == Extent::Fullscreen && handle.version() >= 2;
            for (on, s) in [
                (info.extent == Extent::Maximized, State::Maximized),
                (info.activated, State::Activated),
                (fullscreen, State::Fullscreen),
            ] {
                if on {
                    state.extend_from_slice(&(s as u32).to_ne_bytes());
                }
            }
            handle.state(state);
        }
        if handle.version() >= 3 && old.is_none_or(|o| o.parent != info.parent) {
            let client = handle.client().map(|c| c.id());
            let parent = info
                .parent
                .zip(client)
                .and_then(|(p, c)| self.handle_for(p, &c));
            handle.parent(parent);
        }
        handle.done();
    }
}

/// Announces `window` to `manager`'s client.
pub fn new_wlr<D: ForeignHandler>(
    dh: &DisplayHandle,
    manager: &ZwlrForeignToplevelManagerV1,
    window: WindowId,
) -> Option<ZwlrForeignToplevelHandleV1> {
    let client = manager.client()?;
    let data = HandleData {
        window,
        announced: AtomicBool::new(false),
    };
    let handle = client
        .create_resource::<ZwlrForeignToplevelHandleV1, _, D>(dh, manager.version(), data)
        .ok()?;
    manager.toplevel(&handle);
    Some(handle)
}
