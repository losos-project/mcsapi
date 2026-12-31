//! `org_kde_kwin_appmenu`.

use mcsapi_shell::BusMenu;
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, Weak,
    backend::ClientId, protocol::wl_surface::WlSurface,
};
use wayland_protocols_plasma::appmenu::server::{
    org_kde_kwin_appmenu::{self, OrgKdeKwinAppmenu},
    org_kde_kwin_appmenu_manager::{self, OrgKdeKwinAppmenuManager},
};

use super::{BusMenus, BusMenusHandler};

impl<D: BusMenusHandler> GlobalDispatch<OrgKdeKwinAppmenuManager, (), D> for BusMenus {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        manager: New<OrgKdeKwinAppmenuManager>,
        (): &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(manager, ());
    }
}

impl<D: BusMenusHandler> Dispatch<OrgKdeKwinAppmenuManager, (), D> for BusMenus {
    fn request(
        _host: &mut D,
        _client: &Client,
        _manager: &OrgKdeKwinAppmenuManager,
        request: org_kde_kwin_appmenu_manager::Request,
        (): &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        // Releasing the manager needs nothing.
        if let org_kde_kwin_appmenu_manager::Request::Create { id, surface } = request {
            data_init.init(id, surface.downgrade());
        }
    }
}

impl<D: BusMenusHandler> Dispatch<OrgKdeKwinAppmenu, Weak<WlSurface>, D> for BusMenus {
    fn request(
        host: &mut D,
        _client: &Client,
        object: &OrgKdeKwinAppmenu,
        request: org_kde_kwin_appmenu::Request,
        surface: &Weak<WlSurface>,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // `destroyed` takes the menu away.
        if let org_kde_kwin_appmenu::Request::SetAddress {
            service_name,
            object_path,
        } = request
        {
            let menu = BusMenu::Dbusmenu {
                service: service_name,
                path: object_path,
            };
            Self::name(host, surface, object.id(), Some(menu));
        }
    }

    fn destroyed(
        host: &mut D,
        _client: ClientId,
        object: &OrgKdeKwinAppmenu,
        surface: &Weak<WlSurface>,
    ) {
        Self::name(host, surface, object.id(), None);
    }
}
