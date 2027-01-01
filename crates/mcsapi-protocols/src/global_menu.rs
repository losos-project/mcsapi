//! `mcsapi_global_menu_v1`: apps' menus, for the shell to show outside
//! their windows. An app describes its menus and is told which item the
//! person picked. A process has one set of menus, for all its windows, and
//! may send them over a connection that has no windows. Sandboxed clients
//! see the global too: they reach only menus of their own.

use mcsapi_global_menu::{
    Draft, Item, Mark, Menu, Mistake,
    protocol::server::{
        mcsapi_global_menu_manager_v1::McsapiGlobalMenuManagerV1,
        mcsapi_global_menu_v1::{Error, McsapiGlobalMenuV1, State},
    },
};
use smithay::reexports::wayland_server::{
    Client, Dispatch, DisplayHandle, GlobalDispatch, Resource,
};

use crate::ProtocolHost;

mod protocol;

/// A host whose shell shows apps' menus.
pub trait GlobalMenusHandler:
    ProtocolHost
    + GlobalDispatch<McsapiGlobalMenuManagerV1, ()>
    + Dispatch<McsapiGlobalMenuManagerV1, ()>
    + Dispatch<McsapiGlobalMenuV1, ()>
{
    /// The menus of every app.
    fn global_menus(&mut self) -> &mut GlobalMenus;

    /// The process at the other end of `client`'s connection.
    fn process(&self, client: &Client) -> Option<u32>;

    /// The menus of `process` are different, or gone.
    fn menus_changed(&mut self, process: u32);
}

/// The menus of every app that sent some.
#[derive(Default)]
pub struct GlobalMenus {
    apps: Vec<AppMenus>,
}

/// One app's menus.
struct AppMenus {
    process: u32,
    object: McsapiGlobalMenuV1,
    /// What it is describing now.
    draft: Draft,
    /// What it last committed.
    menus: Vec<Menu>,
}

impl GlobalMenus {
    /// Offers the global.
    #[must_use]
    pub fn new<D: GlobalMenusHandler>(dh: &DisplayHandle) -> Self {
        dh.create_global::<D, McsapiGlobalMenuManagerV1, ()>(2, ());
        Self::default()
    }

    /// The menus of `process`; none if it sent none.
    #[must_use]
    pub fn of(&self, process: u32) -> &[Menu] {
        self.app(process).map_or(&[], |app| &app.menus)
    }

    /// Tells `process` that the person picked `item`, if its menus have it
    /// and it can be picked.
    pub fn pick(&self, process: u32, item: &str) {
        if let Some(app) = self.app(process)
            && app.menus.iter().any(|menu| menu.offers(item))
        {
            app.object.activated(item.to_owned());
        }
    }

    fn app(&self, process: u32) -> Option<&AppMenus> {
        self.apps.iter().find(|app| app.process == process)
    }

    /// The app behind `object`, unless a newer one took its place.
    fn sender(&mut self, object: &McsapiGlobalMenuV1) -> Option<&mut AppMenus> {
        self.apps.iter_mut().find(|app| app.object == *object)
    }

    /// Takes on an app, which has no menus yet. Returns whether it had some.
    fn add(&mut self, process: u32, object: McsapiGlobalMenuV1) -> bool {
        let before = self.apps.len();
        self.apps.retain(|app| app.process != process);
        let replaced = self.apps.len() < before;
        self.apps.push(AppMenus {
            process,
            object,
            draft: Draft::default(),
            menus: Vec::new(),
        });
        replaced
    }

    /// Forgets the app behind `object`, and says which it was.
    fn remove(&mut self, object: &McsapiGlobalMenuV1) -> Option<u32> {
        let index = self.apps.iter().position(|app| app.object == *object)?;
        Some(self.apps.swap_remove(index).process)
    }
}

/// Ends the connection of an app that described its menus wrongly.
fn refuse(object: &McsapiGlobalMenuV1, mistake: Mistake) {
    let code = match mistake {
        Mistake::Unbalanced => Error::Unbalanced,
        Mistake::TooLarge => Error::TooLarge,
    };
    object.post_error(code, mistake.to_string());
}

/// An item as the app sent it.
fn item(id: String, label: String, shortcut: Option<String>, state: State) -> Item {
    let on = state.contains(State::On);
    Item {
        id,
        label,
        shortcut,
        disabled: state.contains(State::Disabled),
        mark: if state.contains(State::Choice) {
            Some(Mark::Choice(on))
        } else {
            state.contains(State::Switch).then_some(Mark::Switch(on))
        },
    }
}
