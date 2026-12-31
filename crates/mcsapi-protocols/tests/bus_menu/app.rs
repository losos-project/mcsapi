//! An app with one surface.

use std::os::unix::net::UnixStream;

use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop,
    protocol::{
        wl_compositor::WlCompositor,
        wl_display::WlDisplay,
        wl_registry::{self, WlRegistry},
        wl_surface::WlSurface,
    },
};
use wayland_protocols_plasma::appmenu::client::{
    org_kde_kwin_appmenu::OrgKdeKwinAppmenu, org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager,
};

use crate::gtk_shell::{
    gtk_shell1::{self, GtkShell1},
    gtk_surface1::GtkSurface1,
};

/// What it was told.
#[derive(Default)]
pub struct Heard {
    compositor: Option<WlCompositor>,
    appmenus: Option<OrgKdeKwinAppmenuManager>,
    gtk: Option<GtkShell1>,
    capabilities: Option<u32>,
}

pub struct App {
    queue: EventQueue<Heard>,
    heard: Heard,
    surface: Option<WlSurface>,
}

impl App {
    pub fn over(stream: UnixStream) -> Self {
        let connection = Connection::from_socket(stream).unwrap();
        let queue = connection.new_event_queue();
        connection.display().get_registry(&queue.handle(), ());
        Self {
            queue,
            heard: Heard::default(),
            surface: None,
        }
    }

    /// Sends what it asked for.
    pub fn send(&self) {
        self.queue.flush().unwrap();
    }

    /// Takes in what it was sent.
    pub fn hear(&mut self) {
        if let Some(sent) = self.queue.prepare_read() {
            // Nothing there is not a failure.
            let _ = sent.read();
        }
        self.queue.dispatch_pending(&mut self.heard).unwrap();
    }

    fn surface(&mut self) -> WlSurface {
        let handle = self.queue.handle();
        let compositor = self.heard.compositor.as_ref().unwrap();
        self.surface
            .get_or_insert_with(|| compositor.create_surface(&handle, ()))
            .clone()
    }

    pub fn appmenu(&mut self) -> OrgKdeKwinAppmenu {
        let surface = self.surface();
        let manager = self.heard.appmenus.as_ref().unwrap();
        manager.create(&surface, &self.queue.handle(), ())
    }

    pub fn gtk_window(&mut self) -> GtkSurface1 {
        let surface = self.surface();
        let shell = self.heard.gtk.as_ref().unwrap();
        shell.get_gtk_surface(&surface, &self.queue.handle(), ())
    }

    pub fn ring(&self, window: Option<&GtkSurface1>) {
        self.heard.gtk.as_ref().unwrap().system_bell(window);
    }

    pub fn capabilities(&self) -> Option<u32> {
        self.heard.capabilities
    }
}

impl Dispatch<WlRegistry, ()> for Heard {
    fn event(
        heard: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        (): &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global {
            name, interface, ..
        } = event
        else {
            return;
        };
        if interface == WlCompositor::interface().name {
            heard.compositor = Some(registry.bind(name, 1, queue, ()));
        } else if interface == OrgKdeKwinAppmenuManager::interface().name {
            heard.appmenus = Some(registry.bind(name, 2, queue, ()));
        } else if interface == GtkShell1::interface().name {
            heard.gtk = Some(registry.bind(name, 1, queue, ()));
        }
    }
}

impl Dispatch<GtkShell1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &GtkShell1,
        gtk_shell1::Event::Capabilities { capabilities }: gtk_shell1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        heard.capabilities = Some(capabilities.into());
    }
}

delegate_noop!(Heard: ignore WlDisplay);
delegate_noop!(Heard: ignore WlCompositor);
delegate_noop!(Heard: ignore WlSurface);
delegate_noop!(Heard: ignore OrgKdeKwinAppmenuManager);
delegate_noop!(Heard: ignore OrgKdeKwinAppmenu);
delegate_noop!(Heard: ignore GtkSurface1);
