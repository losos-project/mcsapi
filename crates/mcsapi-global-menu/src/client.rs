//! The app's side: a Wayland connection of its own that carries the menus.

use wayland_client::{
    ConnectError, DispatchError, EventQueue, Proxy as _, QueueHandle,
    backend::WaylandError,
    globals::{BindError, GlobalError, registry_queue_init},
};

use crate::{
    Entry, Item, Mark, Menu,
    protocol::client::mcsapi_global_menu_v1::{McsapiGlobalMenuV1, State},
};

mod events;

use events::{Events, Goodbye};

/// Why the desktop shows no menus for this app. It then shows them itself.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// There is no Wayland desktop to reach.
    #[error("cannot reach the Wayland desktop")]
    Connect(#[from] ConnectError),
    /// It did not say what it offers.
    #[error("the desktop does not say what it offers")]
    Globals(#[from] GlobalError),
    /// It has no place for apps' menus.
    #[error("the desktop shows no menus of apps")]
    NotOffered(#[from] BindError),
    /// It did not take the request.
    #[error("the desktop does not listen")]
    Send(#[from] WaylandError),
    /// The thread that waits for picks did not start.
    #[error("cannot wait for what is picked")]
    Thread(#[from] std::io::Error),
}

/// The place in the desktop where this process shows its menus. They go away
/// when it is dropped.
#[derive(Debug)]
pub struct Connection {
    wayland: wayland_client::Connection,
    queue: QueueHandle<Events>,
    menu: McsapiGlobalMenuV1,
}

impl Connection {
    /// Reaches the desktop that `WAYLAND_DISPLAY` names. `picked` is called
    /// with the [`Item::id`] of each item the person picks, on a thread of
    /// its own.
    ///
    /// # Errors
    /// There is no such desktop, or it shows no menus of apps.
    pub fn open(picked: impl FnMut(String) + Send + 'static) -> Result<Self, Error> {
        Self::over(wayland_client::Connection::connect_to_env()?, picked)
    }

    /// The same over a connection that is there already.
    ///
    /// # Errors
    /// The desktop at its other end shows no menus of apps.
    pub fn over(
        wayland: wayland_client::Connection,
        picked: impl FnMut(String) + Send + 'static,
    ) -> Result<Self, Error> {
        let (globals, events) = registry_queue_init::<Events>(&wayland)?;
        let queue = events.handle();
        let manager = globals.bind::<events::Manager, _, _>(&queue, 1..=2, ())?;
        let menu = manager.get_global_menu(&queue, ());
        manager.destroy();
        wayland.flush()?;
        Self::listen(events, Events::new(picked))?;
        Ok(Self {
            wayland,
            queue,
            menu,
        })
    }

    /// Shows `menus` in place of the ones before.
    ///
    /// # Errors
    /// The desktop is gone.
    pub fn show(&self, menus: &[Menu]) -> Result<(), Error> {
        for menu in menus {
            self.describe(menu);
        }
        self.menu.commit();
        Ok(self.wayland.flush()?)
    }

    fn describe(&self, menu: &Menu) {
        self.menu.open_menu(Self::fitting(&menu.label));
        for entry in &menu.entries {
            match entry {
                Entry::Item(item) => self.item(item),
                Entry::Menu(menu) => self.describe(menu),
                Entry::Separator => self.menu.separator(),
            }
        }
        self.menu.close_menu();
    }

    fn item(&self, item: &Item) {
        self.menu.item(
            Self::fitting(&item.id),
            Self::fitting(&item.label),
            item.shortcut.as_deref().map(Self::fitting),
            self.state(item),
        );
    }

    /// A desktop from before choices is told of the chosen one as a switch.
    fn state(&self, item: &Item) -> State {
        let on = item.mark.is_some_and(Mark::is_on);
        let (switch, choice) = match item.mark {
            None => (false, false),
            Some(Mark::Switch(_)) => (true, false),
            Some(Mark::Choice(_)) if self.menu.version() >= 2 => (false, true),
            Some(Mark::Choice(chosen)) => (chosen, false),
        };
        let mut state = State::empty();
        state.set(State::Disabled, item.disabled);
        state.set(State::Switch, switch);
        state.set(State::Choice, choice);
        state.set(State::On, on);
        state
    }

    /// As much of `text` as a message has room for: one takes 4096 bytes,
    /// and an item has three texts.
    fn fitting(text: &str) -> String {
        text[..text.floor_char_boundary(1024)].to_owned()
    }

    fn listen(mut queue: EventQueue<Events>, mut events: Events) -> Result<(), Error> {
        std::thread::Builder::new()
            .name("global-menu".to_owned())
            .spawn(move || -> Result<(), DispatchError> {
                while events.wanted() {
                    queue.blocking_dispatch(&mut events)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.menu.destroy();
        // The answer ends the thread.
        self.wayland.display().sync(&self.queue, Goodbye);
        // Without a desktop there is nothing left to take away.
        let _ = self.wayland.flush();
    }
}
