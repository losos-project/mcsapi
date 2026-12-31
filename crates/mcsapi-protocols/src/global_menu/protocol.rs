//! The requests of the global menu's objects.

use mcsapi_global_menu::protocol::server::{
    mcsapi_global_menu_manager_v1::{self, McsapiGlobalMenuManagerV1},
    mcsapi_global_menu_v1::{self, McsapiGlobalMenuV1, State},
};
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, backend::ClientId,
};

use super::{GlobalMenus, GlobalMenusHandler, item, refuse};

impl<D: GlobalMenusHandler> GlobalDispatch<McsapiGlobalMenuManagerV1, (), D> for GlobalMenus {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        manager: New<McsapiGlobalMenuManagerV1>,
        (): &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(manager, ());
    }
}

impl<D: GlobalMenusHandler> Dispatch<McsapiGlobalMenuManagerV1, (), D> for GlobalMenus {
    fn request(
        host: &mut D,
        client: &Client,
        _manager: &McsapiGlobalMenuManagerV1,
        request: mcsapi_global_menu_manager_v1::Request,
        (): &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        // Destroying the manager needs nothing.
        let mcsapi_global_menu_manager_v1::Request::GetGlobalMenu { id } = request else {
            return;
        };
        let object = data_init.init(id, ());
        // Without a process there is no telling which windows are its own.
        if let Some(process) = host.process(client)
            && host.global_menus().add(process, object)
        {
            host.menus_changed(process);
        }
    }
}

impl<D: GlobalMenusHandler> Dispatch<McsapiGlobalMenuV1, (), D> for GlobalMenus {
    fn request(
        host: &mut D,
        _client: &Client,
        object: &McsapiGlobalMenuV1,
        request: mcsapi_global_menu_v1::Request,
        (): &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        use mcsapi_global_menu_v1::Request;

        let Some(app) = host.global_menus().sender(object) else {
            return;
        };
        let described = match request {
            Request::OpenMenu { label } => app.draft.open(label),
            Request::CloseMenu => app.draft.close(),
            Request::Item {
                id,
                label,
                shortcut,
                state,
            } => {
                let state = state.into_result().unwrap_or(State::empty());
                app.draft.item(item(id, label, shortcut, state))
            }
            Request::Separator => app.draft.separator(),
            Request::Commit => match app.draft.finish() {
                Ok(menus) => {
                    let process = app.process;
                    if app.menus != menus {
                        app.menus = menus;
                        host.menus_changed(process);
                    }
                    return;
                }
                Err(mistake) => Err(mistake),
            },
            // `destroyed` takes the menus away.
            _ => return,
        };
        if let Err(mistake) = described {
            refuse(object, mistake);
        }
    }

    fn destroyed(host: &mut D, _client: ClientId, object: &McsapiGlobalMenuV1, (): &()) {
        if let Some(process) = host.global_menus().remove(object) {
            host.menus_changed(process);
        }
    }
}
