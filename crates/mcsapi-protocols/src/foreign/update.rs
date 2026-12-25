//! Keeping both lists in step with the windows.

use super::ForeignHandler;
use std::sync::atomic::Ordering;

use smithay::reexports::wayland_server::Resource;

use super::{
    Entry, Foreign,
    wlr::{HandleData, new_wlr},
};

impl Foreign {
    /// Brings both lists up to date with the windows; called after every
    /// change the shell or a client may have made.
    pub fn update<D: ForeignHandler>(host: &mut D) {
        let infos = host.listed_windows();
        let (dh, output) = (host.display().clone(), host.output().clone());
        let foreign = host.foreign();
        foreign.windows.retain(|id, entry| {
            if infos.contains_key(id) {
                return true;
            }
            foreign.list.remove_toplevel(&entry.ext);
            for handle in &entry.wlr {
                handle.closed();
            }
            false
        });
        // Windows that are new, then what changed, so that a new window's
        // parent already has its handle.
        let mut changed = Vec::new();
        for (&id, info) in &infos {
            match foreign.windows.get_mut(&id) {
                Some(entry) if &entry.info == info => {}
                Some(entry) => {
                    if (&entry.info.title, &entry.info.app_id) != (&info.title, &info.app_id) {
                        entry.ext.send_title(&info.title);
                        entry.ext.send_app_id(&info.app_id);
                        entry.ext.send_done();
                    }
                    changed.push((id, std::mem::replace(&mut entry.info, info.clone())));
                }
                None => {
                    let ext = foreign
                        .list
                        .new_toplevel::<D>(info.title.clone(), info.app_id.clone());
                    let wlr = foreign
                        .managers
                        .iter()
                        .filter_map(|m| new_wlr::<D>(&dh, m, id))
                        .collect();
                    foreign.windows.insert(
                        id,
                        Entry {
                            info: info.clone(),
                            ext,
                            wlr,
                        },
                    );
                }
            }
        }
        for (id, old) in &changed {
            if let Some(entry) = foreign.windows.get(id) {
                for handle in &entry.wlr {
                    foreign.send(&output, handle, &entry.info, Some(old));
                }
            }
        }
        // Handles not announced yet: new windows, and every window for a
        // manager bound since the last update.
        for entry in foreign.windows.values() {
            for handle in &entry.wlr {
                if handle
                    .data::<HandleData>()
                    .is_some_and(|d| !d.announced.load(Ordering::Relaxed))
                {
                    foreign.send(&output, handle, &entry.info, None);
                }
            }
        }
    }
}
