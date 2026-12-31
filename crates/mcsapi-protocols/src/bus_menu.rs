//! Where on the session bus apps have menus, which a shell reads there.
//!
//! - `org_kde_kwin_appmenu`: Qt, KDE and Firefox name a
//!   `com.canonical.dbusmenu`.
//! - `gtk_shell1`: GTK names an `org.gtk.Menus`. Only its first version is
//!   offered: with it, GTK goes on doing itself what it does on a desktop
//!   without the protocol, except for the menu bar and the bell.

use std::sync::{Mutex, PoisonError};

pub use mcsapi_global_menu::protocol::gtk::{gtk_shell1::GtkShell1, gtk_surface1::GtkSurface1};
use mcsapi_shell::BusMenu;
use smithay::{
    reexports::wayland_server::{
        Dispatch, DisplayHandle, GlobalDispatch, Weak, backend::ObjectId,
        protocol::wl_surface::WlSurface,
    },
    wayland::compositor::with_states,
};
pub use wayland_protocols_plasma::appmenu::server::{
    org_kde_kwin_appmenu::OrgKdeKwinAppmenu, org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager,
};

use crate::ProtocolHost;

mod gtk;
mod kde;

/// A host whose shell shows the menus apps have on the session bus.
pub trait BusMenusHandler:
    ProtocolHost
    + GlobalDispatch<OrgKdeKwinAppmenuManager, ()>
    + Dispatch<OrgKdeKwinAppmenuManager, ()>
    + Dispatch<OrgKdeKwinAppmenu, Weak<WlSurface>>
    + GlobalDispatch<GtkShell1, ()>
    + Dispatch<GtkShell1, ()>
    + Dispatch<GtkSurface1, Weak<WlSurface>>
{
    /// The menus of the window `surface` is are somewhere else, or nowhere.
    fn bus_menu_changed(&mut self, surface: &WlSurface);

    /// A GTK app rang the bell, from one of its windows or from none.
    fn gtk_bell(&mut self, surface: Option<WlSurface>);
}

/// The protocols, whose state is kept on the surfaces.
pub struct BusMenus;

/// Where the app says a surface's menus are, and with which object it did.
#[derive(Default)]
struct Named(Mutex<Option<(ObjectId, BusMenu)>>);

impl BusMenus {
    /// Offers the globals. Apps leave out menus of their own when they see
    /// them, so only a shell that shows the ones on the bus should.
    pub fn offer<D: BusMenusHandler>(dh: &DisplayHandle) {
        dh.create_global::<D, OrgKdeKwinAppmenuManager, ()>(2, ());
        dh.create_global::<D, GtkShell1, ()>(1, ());
    }

    /// Where the menus of the window `surface` is are.
    #[must_use]
    pub fn of(surface: &WlSurface) -> Option<BusMenu> {
        with_states(surface, |states| {
            let named = states.data_map.get::<Named>()?;
            let named = named.0.lock().unwrap_or_else(PoisonError::into_inner);
            named.as_ref().map(|(_, menu)| menu.clone())
        })
    }

    /// The app says with `object` where the menus of `surface` are. Without
    /// a `menu` it takes back what it said with the same one, and nothing
    /// that it has said with another since.
    fn name<D: BusMenusHandler>(
        host: &mut D,
        surface: &Weak<WlSurface>,
        object: ObjectId,
        menu: Option<BusMenu>,
    ) {
        // Nothing to say of a surface that is gone.
        let Ok(surface) = surface.upgrade() else {
            return;
        };
        let changed = with_states(&surface, |states| {
            let named = states.data_map.get_or_insert_threadsafe(Named::default);
            let mut named = named.0.lock().unwrap_or_else(PoisonError::into_inner);
            let before = named.as_ref().map(|(_, menu)| menu.clone());
            let own = named.as_ref().is_some_and(|(by, _)| *by == object);
            if menu.is_some() || own {
                *named = menu.map(|menu| (object, menu));
            }
            before != named.as_ref().map(|(_, menu)| menu.clone())
        });
        if changed {
            host.bus_menu_changed(&surface);
        }
    }
}
