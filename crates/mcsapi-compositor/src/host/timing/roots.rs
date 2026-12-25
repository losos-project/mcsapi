//! Which surface trees there are, and which of them a frame shows.

use smithay::{
    desktop::{PopupManager, layer_map_for_output},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use super::super::Host;
use crate::Shell;

/// `root` and its popups, each a surface tree of its own.
fn with_popups(root: WlSurface) -> impl Iterator<Item = WlSurface> {
    let popups = PopupManager::popups_for_surface(&root)
        .map(|(popup, _)| popup.wl_surface().clone())
        .collect::<Vec<_>>();
    std::iter::once(root).chain(popups)
}

impl<S: Shell + 'static> Host<S> {
    /// The roots of the surface trees a frame shows: windows and panels
    /// with their popups, layer surfaces, an input method's popups and the
    /// cursor, or only the locker and the cursor while locked.
    pub(super) fn shown_roots(&self) -> Vec<WlSurface> {
        let cursor = self.cursors.surface().cloned();
        if self.lock.locked {
            return self
                .lock
                .mapped()
                .cloned()
                .into_iter()
                .chain(cursor)
                .collect();
        }
        let windows = self
            .space
            .elements()
            .filter_map(|w| w.toplevel().map(|t| t.wl_surface().clone()));
        let layers = layer_map_for_output(&self.output)
            .layers()
            .map(|l| l.wl_surface().clone())
            .collect::<Vec<_>>();
        windows
            .chain(layers)
            .flat_map(with_popups)
            .chain(self.input_method.shown_surfaces().cloned())
            .chain(cursor)
            .collect()
    }

    /// The roots of every surface tree, shown or not.
    pub(super) fn all_roots(&self) -> Vec<WlSurface> {
        let windows = self
            .windows
            .values()
            .filter_map(|w| w.toplevel())
            .chain(self.unmanaged.iter().filter_map(|w| w.toplevel()))
            .chain(self.layers.iter().filter_map(|l| l.window.toplevel()))
            .map(|t| t.wl_surface().clone());
        let layers = layer_map_for_output(&self.output)
            .layers()
            .map(|l| l.wl_surface().clone())
            .collect::<Vec<_>>();
        windows
            .chain(layers)
            .flat_map(with_popups)
            .chain(self.lock.mapped().cloned())
            .chain(self.input_method.surfaces().cloned())
            .chain(self.cursors.surface().cloned())
            .collect()
    }
}
