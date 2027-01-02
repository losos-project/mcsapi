//! Window lists for taskbars, docks and window switchers outside the shell:
//!
//! - `ext_foreign_toplevel_list_v1`: each window's title and app ID.
//! - `zwlr_foreign_toplevel_manager_v1`: the same plus parent, whether the
//!   window is focused, maximized or fullscreen, and requests to change
//!   that, close it or minimize it (waybar's taskbar, rofi's window mode). Focusing goes
//!   through `Shell::activate`, maximizing and minimizing through
//!   `Shell::client_request`, as if the window had asked; restoring a
//!   minimized window focuses it. Minimized is not reported, since the shell
//!   does not say which of its unplaced windows are minimized.
//!
//! Both list every window, so sandboxed clients do not see them.

use std::collections::HashMap;

use mcsapi::WindowId;
use smithay::{
    reexports::{
        wayland_protocols_wlr::foreign_toplevel::v1::server::{
            zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
            zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
        },
        wayland_server::{Dispatch, DisplayHandle, GlobalDispatch},
    },
    wayland::foreign_toplevel_list::{
        ForeignToplevelHandle, ForeignToplevelListHandler, ForeignToplevelListState,
    },
};

use crate::ProtocolHost;
use mcsapi_shell::Extent;

mod update;
mod wlr;

pub use wlr::HandleData;

/// What the lists tell about a window.
#[derive(Clone, Default, PartialEq)]
pub struct Info {
    /// Its title.
    pub title: String,
    /// The app it belongs to.
    pub app_id: String,
    /// The window it hangs from, as a dialog does.
    pub parent: Option<WindowId>,
    /// Whether it has the focus.
    pub activated: bool,
    /// How much of its display it has.
    pub extent: Extent,
}

struct Entry {
    info: Info,
    ext: ForeignToplevelHandle,
    /// One per bound wlr manager.
    wlr: Vec<ZwlrForeignToplevelHandleV1>,
}

/// What a taskbar asks of a window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ask {
    /// Bring it up and give it the focus.
    Activate,
    /// Close it.
    Close,
    /// Toggle maximized.
    Maximize,
    /// Put it out of sight.
    Minimize,
    /// Give it its whole display, or take that back.
    Fullscreen(bool),
}

/// A host whose windows taskbars list.
pub trait ForeignHandler:
    ProtocolHost
    + ForeignToplevelListHandler
    + GlobalDispatch<ZwlrForeignToplevelManagerV1, ()>
    + Dispatch<ZwlrForeignToplevelManagerV1, ()>
    + Dispatch<ZwlrForeignToplevelHandleV1, HandleData>
{
    /// The lists and what they were told.
    fn foreign(&mut self) -> &mut Foreign;

    /// Every window now.
    fn listed_windows(&self) -> HashMap<WindowId, Info>;

    /// Carries out what a taskbar asked of `window`, if it is still there.
    fn asked(&mut self, window: WindowId, ask: Ask);
}

/// The window lists.
pub struct Foreign {
    list: ForeignToplevelListState,
    managers: Vec<ZwlrForeignToplevelManagerV1>,
    windows: HashMap<WindowId, Entry>,
}

impl Foreign {
    /// Offers the globals.
    #[must_use]
    pub fn new<D: ForeignHandler>(dh: &DisplayHandle) -> Self {
        dh.create_global::<D, ZwlrForeignToplevelManagerV1, ()>(3, ());
        Self {
            list: ForeignToplevelListState::new_with_filter::<D>(dh, |client| D::trusted(client)),
            managers: Vec::new(),
            windows: HashMap::new(),
        }
    }

    /// Smithay's part of the state, for its own handler.
    pub fn list(&mut self) -> &mut ForeignToplevelListState {
        &mut self.list
    }

    /// The window an `ext_foreign_toplevel_list_v1` handle stands for.
    #[must_use]
    pub fn window(&self, identifier: &str) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|(_, entry)| entry.ext.identifier() == identifier)
            .map(|(&id, _)| id)
    }
}
