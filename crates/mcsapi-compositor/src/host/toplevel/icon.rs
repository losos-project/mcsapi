//! `xdg_toplevel_icon_manager_v1`: a window's own icon.

use std::sync::atomic::{AtomicBool, Ordering};

use smithay::{
    reexports::{
        wayland_protocols::xdg::{
            shell::server::xdg_toplevel::XdgToplevel,
            toplevel_icon::v1::server::{
                xdg_toplevel_icon_manager_v1::XdgToplevelIconManagerV1,
                xdg_toplevel_icon_v1::{Request, XdgToplevelIconV1},
            },
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, backend::ClientId, delegate_dispatch,
            delegate_global_dispatch, protocol::wl_surface::WlSurface,
        },
    },
    wayland::{
        compositor::with_states,
        xdg_toplevel_icon::{
            ToplevelIconCachedState, XdgToplevelIconHandler, XdgToplevelIconManager,
            XdgToplevelIconManagerUserData, XdgToplevelIconUserData,
        },
    },
};

use super::super::Host;
use mcsapi_client_memory::read;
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
    // The largest one has the most detail to scale down from.
    let image = buffers
        .iter()
        .filter_map(|(buffer, _scale)| {
            let image = read(buffer).ok()?;
            // The protocol only allows square ones.
            let size = u32::try_from(image.width).ok()?;
            let rgba = image.rgba;
            (image.width == image.height).then_some(IconImage { size, rgba })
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

/// As smithay does it, without its mistake of disconnecting a client that
/// destroys an icon and then the icon's buffer, as Qt does. It hears of the
/// first only after the second, and then stops watching any other buffer
/// than this one.
impl<S: Shell + 'static> Dispatch<XdgToplevelIconV1, XdgToplevelIconUserData> for Host<S> {
    fn request(
        host: &mut Self,
        client: &Client,
        icon: &XdgToplevelIconV1,
        request: Request,
        data: &XdgToplevelIconUserData,
        dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match &request {
            Request::Destroy => {
                <Self as Dispatch<_, _>>::destroyed(host, client.id(), icon, data);
            }
            // The second time replaces the first, and leaves smithay with
            // another watch on the buffer to stop: the one that is there.
            Request::AddBuffer { buffer, scale } => {
                let (buffer, scale) = (buffer.clone(), *scale);
                let again = Request::AddBuffer { buffer, scale };
                XdgToplevelIconManager::request(host, client, icon, again, data, dh, data_init);
            }
            _ => {}
        }
        XdgToplevelIconManager::request(host, client, icon, request, data, dh, data_init);
    }

    fn destroyed(
        host: &mut Self,
        client: ClientId,
        icon: &XdgToplevelIconV1,
        data: &XdgToplevelIconUserData,
    ) {
        XdgToplevelIconManager::destroyed(host, client, icon, data);
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [XdgToplevelIconManagerV1: XdgToplevelIconManagerUserData] => XdgToplevelIconManager);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [XdgToplevelIconManagerV1: ()] => XdgToplevelIconManager);
