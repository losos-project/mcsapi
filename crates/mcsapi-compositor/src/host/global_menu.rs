//! The apps' menus, which the shell is told of window by window.

use mcsapi::WindowId;
use mcsapi_global_menu::protocol::server::{
    mcsapi_global_menu_manager_v1::McsapiGlobalMenuManagerV1,
    mcsapi_global_menu_v1::McsapiGlobalMenuV1,
};
use mcsapi_protocols::global_menu::{GlobalMenus, GlobalMenusHandler};
use mcsapi_shell::{Shell, WindowHint};
use smithay::reexports::wayland_server::{Client, delegate_dispatch, delegate_global_dispatch};

use super::Host;

impl<S: Shell + 'static> Host<S> {
    /// Tells the shell of the menus a new window's app has already.
    pub(super) fn hint_menus(&mut self, window: WindowId) {
        let Some(process) = self.process_behind(window) else {
            return;
        };
        let menus = self.global_menus.of(process);
        if !menus.is_empty() {
            let menus = menus.to_vec();
            self.shell.window_hint(window, WindowHint::Menus(menus));
        }
    }

    /// The person picked `item` from the menus of `window`'s app.
    pub(super) fn pick_menu_item(&self, window: WindowId, item: &str) {
        if let Some(process) = self.process_behind(window) {
            self.global_menus.pick(process, item);
        }
    }

    /// The process whose window it is.
    fn process_behind(&self, window: WindowId) -> Option<u32> {
        self.process_of(self.windows.get(&window)?.toplevel()?.wl_surface())
    }
}

impl<S: Shell + 'static> GlobalMenusHandler for Host<S> {
    fn global_menus(&mut self) -> &mut GlobalMenus {
        &mut self.global_menus
    }

    fn process(&self, client: &Client) -> Option<u32> {
        self.process_at(client.id())
    }

    fn menus_changed(&mut self, process: u32) {
        let menus = self.global_menus.of(process).to_vec();
        let windows: Vec<WindowId> = self.windows.keys().copied().collect();
        for window in windows {
            if self.process_behind(window) == Some(process) {
                self.shell
                    .window_hint(window, WindowHint::Menus(menus.clone()));
            }
        }
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [McsapiGlobalMenuManagerV1: ()] => GlobalMenus);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [McsapiGlobalMenuManagerV1: ()] => GlobalMenus);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [McsapiGlobalMenuV1: ()] => GlobalMenus);
