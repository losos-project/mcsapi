//! What the desktop says to the app.

use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::GlobalListContents,
    protocol::{
        wl_callback::{self, WlCallback},
        wl_registry::{self, WlRegistry},
    },
};

use crate::protocol::client::{
    mcsapi_global_menu_manager_v1::{self, McsapiGlobalMenuManagerV1},
    mcsapi_global_menu_v1::{self, McsapiGlobalMenuV1},
};

pub(super) type Manager = McsapiGlobalMenuManagerV1;

/// Marks the last answer the app waits for.
pub(super) struct Goodbye;

/// Passes on what the person picks.
pub(super) struct Events {
    picked: Box<dyn FnMut(String) + Send>,
    over: bool,
}

impl Events {
    pub(super) fn new(picked: impl FnMut(String) + Send + 'static) -> Self {
        Self {
            picked: Box::new(picked),
            over: false,
        }
    }

    /// Whether the app still shows its menus.
    pub(super) const fn wanted(&self) -> bool {
        !self.over
    }
}

impl Dispatch<McsapiGlobalMenuV1, ()> for Events {
    fn event(
        events: &mut Self,
        _: &McsapiGlobalMenuV1,
        event: mcsapi_global_menu_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let mcsapi_global_menu_v1::Event::Activated { id } = event;
        (events.picked)(id);
    }
}

impl Dispatch<WlCallback, Goodbye> for Events {
    fn event(
        events: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        _: &Goodbye,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        events.over = true;
    }
}

impl Dispatch<McsapiGlobalMenuManagerV1, ()> for Events {
    fn event(
        _: &mut Self,
        _: &McsapiGlobalMenuManagerV1,
        _: mcsapi_global_menu_manager_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Events {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
