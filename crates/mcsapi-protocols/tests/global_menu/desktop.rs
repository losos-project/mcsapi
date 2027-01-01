//! A desktop that has nothing but the global menu, and apps on it.

use std::{
    os::unix::net::UnixStream,
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};

use mcsapi_global_menu::{
    Connection, Menu,
    protocol::server::{
        mcsapi_global_menu_manager_v1::McsapiGlobalMenuManagerV1,
        mcsapi_global_menu_v1::McsapiGlobalMenuV1,
    },
};
use mcsapi_protocols::{
    ProtocolHost,
    global_menu::{GlobalMenus, GlobalMenusHandler},
};
use smithay::{
    output::Output,
    reexports::wayland_server::{
        Client, Display, DisplayHandle, backend::ClientData, delegate_dispatch,
        delegate_global_dispatch,
    },
    utils::{Logical, Point, Rectangle},
};

/// The process of every app here.
const PROCESS: u32 = 7;

struct Host {
    menus: GlobalMenus,
    changes: usize,
}

struct NoData;

impl ClientData for NoData {}

impl ProtocolHost for Host {
    fn display(&self) -> &DisplayHandle {
        unreachable!("the global menu asks for no display")
    }

    fn output(&self) -> &Output {
        unreachable!("the global menu asks for no output")
    }

    fn area_of(&self, _output: &Output) -> Option<Rectangle<i32, Logical>> {
        None
    }

    fn area_at(&self, _point: Point<i32, Logical>) -> Rectangle<i32, Logical> {
        Rectangle::default()
    }

    fn trusted(_: &Client) -> bool {
        false
    }
}

impl GlobalMenusHandler for Host {
    fn global_menus(&mut self) -> &mut GlobalMenus {
        &mut self.menus
    }

    fn process(&self, _: &Client) -> Option<u32> {
        Some(PROCESS)
    }

    fn menus_changed(&mut self, process: u32) {
        assert_eq!(process, PROCESS);
        self.changes += 1;
    }
}

delegate_global_dispatch!(Host: [McsapiGlobalMenuManagerV1: ()] => GlobalMenus);
delegate_dispatch!(Host: [McsapiGlobalMenuManagerV1: ()] => GlobalMenus);
delegate_dispatch!(Host: [McsapiGlobalMenuV1: ()] => GlobalMenus);

/// An app that shows menus.
pub struct App {
    pub menu: Connection,
    pub picked: mpsc::Receiver<String>,
}

/// The desktop's side.
pub struct Desktop {
    display: Display<Host>,
    host: Host,
}

impl Default for Desktop {
    fn default() -> Self {
        let display = Display::new().unwrap();
        let host = Host {
            menus: GlobalMenus::new::<Host>(&display.handle()),
            changes: 0,
        };
        Self { display, host }
    }
}

impl Desktop {
    /// Starts an app and waits until it is there.
    pub fn app(&mut self) -> App {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let mut handle = self.display.handle();
        handle.insert_client(ours, Arc::new(NoData)).unwrap();
        let started = thread::spawn(move || {
            let (pick, picked) = mpsc::channel();
            let wayland = wayland_client::Connection::from_socket(theirs).unwrap();
            let menu = Connection::over(wayland, move |id| pick.send(id).unwrap()).unwrap();
            App { menu, picked }
        });
        while !started.is_finished() {
            self.answer();
        }
        started.join().unwrap()
    }

    /// The menus, once they are other ones than before.
    pub fn changed(&mut self) -> Vec<Menu> {
        let before = std::mem::take(&mut self.host.changes);
        assert_eq!(before, 0, "a change nobody asked for");
        while self.host.changes == 0 {
            self.answer();
        }
        self.host.changes = 0;
        self.host.menus.of(PROCESS).to_vec()
    }

    /// The person picks an item.
    pub fn pick(&mut self, id: &str) {
        self.host.menus.pick(PROCESS, id);
        self.answer();
    }

    fn answer(&mut self) {
        self.display.dispatch_clients(&mut self.host).unwrap();
        self.display.flush_clients().unwrap();
        thread::sleep(Duration::from_millis(1));
    }
}
