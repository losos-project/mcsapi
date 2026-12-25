//! Keeping both lists in step with the windows.

use std::{collections::HashMap, sync::atomic::Ordering};

use mcsapi::WindowId;
use smithay::reexports::wayland_server::Resource;

use super::{
    super::Host,
    Entry, Info,
    wlr::{HandleData, new_wlr},
};
use crate::Shell;

impl<S: Shell + 'static> Host<S> {
    /// Brings both lists up to date with the windows; called after every
    /// change the shell or a client may have made.
    pub(in crate::host) fn update_foreign(&mut self) {
        let placements = self.shell.placements();
        let focused = self.shell.focused();
        let infos: HashMap<WindowId, Info> = self
            .windows
            .iter()
            .map(|(&id, window)| {
                let (title, app_id) = Self::names(window);
                let parent = window.toplevel().and_then(|t| self.parent_of(t));
                let info = Info {
                    title,
                    app_id,
                    parent,
                    activated: focused == Some(id),
                    maximized: placements.iter().any(|p| p.window == id && p.maximized),
                };
                (id, info)
            })
            .collect();

        let dh = self.display.clone();
        let foreign = &mut self.foreign;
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
                        .new_toplevel::<Self>(info.title.clone(), info.app_id.clone());
                    let wlr = foreign
                        .managers
                        .iter()
                        .filter_map(|m| new_wlr::<S>(&dh, m, id))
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
        let foreign = &self.foreign;
        for (id, old) in &changed {
            if let Some(entry) = foreign.windows.get(id) {
                for handle in &entry.wlr {
                    foreign.send(&self.output, handle, &entry.info, Some(old));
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
                    foreign.send(&self.output, handle, &entry.info, None);
                }
            }
        }
    }
}
