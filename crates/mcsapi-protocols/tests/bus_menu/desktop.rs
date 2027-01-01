//! A desktop that has nothing but surfaces and where their menus are.

use std::{os::unix::net::UnixStream, sync::Arc};

use mcsapi_protocols::{
    ProtocolHost,
    bus_menu::{
        BusMenus, BusMenusHandler, GtkShell1, GtkSurface1, OrgKdeKwinAppmenu,
        OrgKdeKwinAppmenuManager,
    },
};
use mcsapi_shell::BusMenu;
use smithay::{
    delegate_compositor,
    output::Output,
    reexports::wayland_server::{
        Client, Display, DisplayHandle, Weak, backend::ClientData, delegate_dispatch,
        delegate_global_dispatch, protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle},
    wayland::compositor::{CompositorClientState, CompositorHandler, CompositorState},
};

use crate::app::App;

struct Host {
    surfaces: CompositorState,
    /// The one surface there is, once it said something.
    window: Option<WlSurface>,
    changes: usize,
    bells: Vec<bool>,
}

#[derive(Default)]
struct Connected(CompositorClientState);

impl ClientData for Connected {}

impl CompositorHandler for Host {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.surfaces
    }

    fn client_compositor_state<'client>(
        &self,
        client: &'client Client,
    ) -> &'client CompositorClientState {
        &client.get_data::<Connected>().unwrap().0
    }

    fn commit(&mut self, _: &WlSurface) {}
}

impl ProtocolHost for Host {
    fn display(&self) -> &DisplayHandle {
        unreachable!("the menus ask for no display")
    }

    fn output(&self) -> &Output {
        unreachable!("the menus ask for no output")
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

impl BusMenusHandler for Host {
    fn bus_menu_changed(&mut self, surface: &WlSurface) {
        self.window = Some(surface.clone());
        self.changes += 1;
    }

    fn gtk_bell(&mut self, surface: Option<WlSurface>) {
        self.bells.push(surface.is_some());
    }
}

delegate_compositor!(Host);
delegate_global_dispatch!(Host: [OrgKdeKwinAppmenuManager: ()] => BusMenus);
delegate_dispatch!(Host: [OrgKdeKwinAppmenuManager: ()] => BusMenus);
delegate_dispatch!(Host: [OrgKdeKwinAppmenu: Weak<WlSurface>] => BusMenus);
delegate_global_dispatch!(Host: [GtkShell1: ()] => BusMenus);
delegate_dispatch!(Host: [GtkShell1: ()] => BusMenus);
delegate_dispatch!(Host: [GtkSurface1: Weak<WlSurface>] => BusMenus);

/// The desktop's side.
pub struct Desktop {
    display: Display<Host>,
    host: Host,
}

impl Default for Desktop {
    fn default() -> Self {
        let display = Display::new().unwrap();
        let handle = display.handle();
        BusMenus::offer::<Host>(&handle);
        let host = Host {
            surfaces: CompositorState::new::<Host>(&handle),
            window: None,
            changes: 0,
            bells: Vec::new(),
        };
        Self { display, host }
    }
}

impl Desktop {
    /// Starts an app, which has heard what there is.
    pub fn app(&mut self) -> App {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let mut handle = self.display.handle();
        handle
            .insert_client(ours, Arc::new(Connected::default()))
            .unwrap();
        let mut app = App::over(theirs);
        self.answer(&mut app);
        app
    }

    /// Does what `app` asked for, and tells it what comes of it.
    pub fn answer(&mut self, app: &mut App) {
        app.send();
        self.display.dispatch_clients(&mut self.host).unwrap();
        self.display.flush_clients().unwrap();
        app.hear();
    }

    /// Where the window's menus are.
    pub fn menu(&self) -> Option<BusMenu> {
        BusMenus::of(self.host.window.as_ref().unwrap())
    }

    /// How often they changed.
    pub fn changes(&self) -> usize {
        self.host.changes
    }

    /// The bells that rang, and whether each was a window's.
    pub fn bells(&self) -> &[bool] {
        &self.host.bells
    }
}
