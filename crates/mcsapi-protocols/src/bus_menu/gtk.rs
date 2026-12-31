//! `gtk_shell1`.

use mcsapi_global_menu::protocol::gtk::{
    gtk_shell1::{self, Capability, GtkShell1},
    gtk_surface1::{self, GtkSurface1},
};
use mcsapi_shell::{BusMenu, GtkMenu};
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, Weak,
    backend::ClientId, protocol::wl_surface::WlSurface,
};

use super::{BusMenus, BusMenusHandler};

impl<D: BusMenusHandler> GlobalDispatch<GtkShell1, (), D> for BusMenus {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        shell: New<GtkShell1>,
        (): &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        let shell = data_init.init(shell, ());
        // An app menu, which GTK 3 still has, stays in the app's window.
        shell.capabilities(Capability::GlobalMenuBar);
    }
}

impl<D: BusMenusHandler> Dispatch<GtkShell1, (), D> for BusMenus {
    fn request(
        host: &mut D,
        _client: &Client,
        _shell: &GtkShell1,
        request: gtk_shell1::Request,
        (): &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        match request {
            gtk_shell1::Request::GetGtkSurface {
                gtk_surface,
                surface,
            } => {
                data_init.init(gtk_surface, surface.downgrade());
            }
            gtk_shell1::Request::SystemBell { surface } => {
                let surface = surface.as_ref().and_then(GtkSurface1::data);
                host.gtk_bell(surface.and_then(|surface: &Weak<WlSurface>| surface.upgrade().ok()));
            }
            // Focus goes by `xdg_activation_v1`.
            _ => {}
        }
    }
}

impl<D: BusMenusHandler> Dispatch<GtkSurface1, Weak<WlSurface>, D> for BusMenus {
    fn request(
        host: &mut D,
        _client: &Client,
        object: &GtkSurface1,
        request: gtk_surface1::Request,
        surface: &Weak<WlSurface>,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // GTK says the rest in standard protocols as well.
        let gtk_surface1::Request::SetDbusProperties {
            menubar_path,
            window_object_path,
            application_object_path,
            unique_bus_name,
            ..
        } = request
        else {
            return;
        };
        let menu = unique_bus_name.zip(menubar_path);
        let menu = menu.map(|(service, menu_bar)| {
            BusMenu::Gtk(GtkMenu {
                service,
                menu_bar,
                window: window_object_path,
                application: application_object_path,
            })
        });
        Self::name(host, surface, object.id(), menu);
    }

    fn destroyed(host: &mut D, _client: ClientId, object: &GtkSurface1, surface: &Weak<WlSurface>) {
        Self::name(host, surface, object.id(), None);
    }
}
