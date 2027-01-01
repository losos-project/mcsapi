//! The locker's surface for one display, as large as it and where it is.

use mcsapi::Geometry;
use mcsapi_nearest::Nearest;

use super::{super::Host, Cover};
use mcsapi_shell::Shell;

impl Cover {
    /// Puts it where its display is now, and sizes it so.
    pub(super) fn place(&mut self, area: Option<Geometry>) {
        self.area = area;
        let Some(area) = area else {
            return;
        };
        let [width, height] = [area.size.w, area.size.h].map(|n| Nearest::<u32>::nearest(n.max(1)));
        let size = (width, height).into();
        let changed = self
            .surface
            .with_pending_state(|state| state.size.replace(size) != Some(size));
        if changed {
            self.surface.send_configure();
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Puts the locker's surfaces where their displays are now.
    pub(in crate::host) fn arrange_lock(&mut self) {
        let mut covers = std::mem::take(&mut self.lock.surfaces);
        covers.retain(|cover| cover.surface.alive());
        for cover in &mut covers {
            cover.place(self.displays_area(&cover.output));
        }
        self.lock.surfaces = covers;
    }
}
