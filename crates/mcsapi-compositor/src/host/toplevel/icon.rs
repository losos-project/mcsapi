//! `xdg_toplevel_icon_manager_v1`: a window's own icon.

use std::sync::atomic::{AtomicBool, Ordering};

use smithay::{
    delegate_xdg_toplevel_icon,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    wayland::{
        compositor::with_states,
        shm::with_buffer_contents,
        xdg_toplevel_icon::{ToplevelIconCachedState, XdgToplevelIconHandler},
    },
};

use super::super::Host;
use mcsapi_shell::{Icon, IconImage, Shell, WindowHint};

impl<S: Shell + 'static> Host<S> {
    /// After a commit: a new icon takes effect with it.
    pub(in crate::host) fn icon_committed(&mut self, surface: &WlSurface) {
        if !take_icon_pending(surface) {
            return;
        }
        if let Some((id, _)) = self.wayland_window_of(surface) {
            let icon = icon_of(surface).unwrap_or_default();
            self.shell.window_hint(id, WindowHint::Icon(icon));
        }
    }
}

/// The surface's current icon, with its largest image converted to RGBA.
pub(super) fn icon_of(surface: &WlSurface) -> Option<Icon> {
    let (name, buffers) = with_states(surface, |states| {
        let mut cached = states.cached_state.get::<ToplevelIconCachedState>();
        let current = cached.current();
        (
            current.icon_name().map(str::to_owned),
            current.buffers().to_vec(),
        )
    });
    // The protocol only allows square ARGB8888 shm buffers; the largest one
    // has the most detail to scale down from.
    let image = buffers
        .iter()
        .filter_map(|(buffer, _scale)| {
            with_buffer_contents(buffer, |ptr, len, data| {
                let size = u32::try_from(data.width).ok()?;
                let stride = usize::try_from(data.stride).ok()?;
                let offset = usize::try_from(data.offset).ok()?;
                let rows = usize::try_from(data.height).ok()?;
                let row_bytes = size as usize * 4;
                let end = offset.checked_add(stride.checked_mul(rows)?)?;
                if end > len || stride < row_bytes {
                    return None;
                }
                // SAFETY: smithay maps the pool for the duration of this
                // closure, and the range was checked against its length.
                let pool = unsafe { std::slice::from_raw_parts(ptr, len) };
                let mut rgba = Vec::with_capacity(row_bytes * rows);
                for row in pool[offset..end].chunks_exact(stride) {
                    // Little-endian ARGB8888 is B, G, R, A in memory.
                    for p in row[..row_bytes].as_chunks::<4>().0 {
                        rgba.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
                    }
                }
                Some(IconImage { size, rgba })
            })
            .ok()
            .flatten()
        })
        .max_by_key(|image| image.size);
    (name.is_some() || image.is_some()).then_some(Icon { name, image })
}

/// Whether the surface's icon changed with its last commit; clears the mark.
pub(super) fn take_icon_pending(surface: &WlSurface) -> bool {
    with_states(surface, |states| {
        states
            .data_map
            .get::<IconPending>()
            .is_some_and(|p| p.0.swap(false, Ordering::Relaxed))
    })
}

/// Set on a surface whose icon changes with its next commit.
#[derive(Default)]
struct IconPending(AtomicBool);

impl<S: Shell + 'static> XdgToplevelIconHandler for Host<S> {
    fn set_icon(&mut self, _toplevel: XdgToplevel, surface: WlSurface) {
        with_states(&surface, |states| {
            states
                .data_map
                .insert_if_missing_threadsafe(IconPending::default);
            if let Some(pending) = states.data_map.get::<IconPending>() {
                pending.0.store(true, Ordering::Relaxed);
            }
        });
    }
}

delegate_xdg_toplevel_icon!(@<S: Shell + 'static> Host<S>);
