//! Buffers from the GPU on the bare seat, and waiting for their fences.

use std::io;

use smithay::{
    backend::allocator::{Buffer as _, dmabuf::Dmabuf},
    delegate_dmabuf, delegate_drm_syncobj,
    reexports::{
        calloop::{EventSource, Interest},
        wayland_server::{Client, DisplayHandle, Resource, protocol::wl_surface::WlSurface},
    },
    wayland::{
        compositor::{
            BufferAssignment, CompositorHandler as _, SurfaceAttributes, add_blocker, with_states,
        },
        dmabuf::{DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier, get_dmabuf},
        drm_syncobj::{DrmSyncobjCachedState, DrmSyncobjHandler, DrmSyncobjState},
    },
};
use tracing::{info, warn};

use super::{Host, backend::Backend};
use copied::Copying;
use mcsapi_shell::Shell;

mod copied;

/// Offers buffers from the GPU, and explicit fences for them, on the bare
/// seat only: the feedback names the DRM device clients should allocate on,
/// and the nested window has none.
pub(super) fn offer<S: Shell + 'static>(
    dh: &DisplayHandle,
    dmabuf_state: &mut DmabufState,
    backend: &Backend,
) -> (Option<DmabufGlobal>, Option<DrmSyncobjState>) {
    match backend {
        Backend::Kms(k) => {
            let global = match k.dmabuf_feedback() {
                Ok(feedback) => {
                    Some(dmabuf_state.create_global_with_default_feedback::<Host<S>>(dh, &feedback))
                }
                // Clients still draw into shared memory, in software.
                Err(e) => {
                    info!(reason = %e, "no dma-buf buffers offered");
                    None
                }
            };
            // The protocol only carries fences for dma-buf buffers.
            let syncobj = global
                .as_ref()
                .and(k.syncobj_device())
                .map(|device| DrmSyncobjState::new::<Host<S>>(dh, device));
            (global, syncobj)
        }
        Backend::Winit(_) => (None, None),
    }
}

impl<S: Shell> Host<S> {
    /// Copies, for the frame that is drawn now, what clients drew on the GPU
    /// after their first drawing since the last one.
    pub(super) fn copy_the_rest(&mut self) {
        if let Backend::Kms(kms) = &mut self.backend
            && let Some(copier) = &mut kms.copier
        {
            let renderer = &mut kms.renderer;
            Copying { renderer, copier }.rest();
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Holds back a commit whose new dma-buf the client's GPU has not
    /// finished drawing, until it has: the explicit acquire point when the
    /// client sent one, else the buffer's implicit fences. Drawing it
    /// earlier would sample a half-drawn frame where the driver does not
    /// wait on the fences itself, or stall the compositor's whole frame on
    /// one client where it does.
    pub(super) fn wait_for_buffer(&mut self, surface: &WlSurface) {
        let (acquire, dmabuf) = with_states(surface, |states| {
            let acquire = states
                .cached_state
                .get::<DrmSyncobjCachedState>()
                .pending()
                .acquire_point
                .clone();
            let dmabuf = match &states
                .cached_state
                .get::<SurfaceAttributes>()
                .pending()
                .buffer
            {
                Some(BufferAssignment::NewBuffer(buffer)) => get_dmabuf(buffer).ok().cloned(),
                _ => None,
            };
            (acquire, dmabuf)
        });
        let (Some(dmabuf), Some(client)) = (dmabuf, surface.client()) else {
            return;
        };
        if let Some(acquire) = acquire {
            match acquire.generate_blocker() {
                Ok((blocker, source)) => {
                    if self.unblock_when(source, client.clone()) {
                        add_blocker(surface, blocker);
                        return;
                    }
                }
                // Explicit sync is only offered where this works; if it
                // still fails, fall back to the implicit fences below.
                Err(e) => warn!(error = %e, "cannot wait on an acquire point"),
            }
        }
        // `Err` here means every fence has already signalled.
        if let Ok((blocker, source)) = dmabuf.generate_blocker(Interest::READ)
            && self.unblock_when(source, client)
        {
            add_blocker(surface, blocker);
        }
    }

    /// Brings what `surface` drew on the GPU to a renderer that is the
    /// processor. Now, when the client's GPU has finished it, rather than in
    /// a frame, which would wait for each window's copy in turn.
    pub(super) fn copy_from_the_gpu(&mut self, surface: &WlSurface) {
        if let Backend::Kms(kms) = &mut self.backend
            && let Some(copier) = &mut kms.copier
        {
            let renderer = &mut kms.renderer;
            Copying { renderer, copier }.tree(surface);
        }
    }

    /// Whether something drawn on the GPU is only copied in the next frame.
    pub(super) fn copies_wait(&self) -> bool {
        let Backend::Kms(kms) = &self.backend else {
            return false;
        };
        kms.copier.as_ref().is_some_and(|c| c.late.waits())
    }

    /// Re-evaluates `client`'s blocked commits once `source` fires; false
    /// if the source could not be put on the loop.
    fn unblock_when<Src>(&self, source: Src, client: Client) -> bool
    where
        Src: EventSource<Event = (), Ret = io::Result<()>> + 'static,
    {
        let inserted = self.loop_handle.insert_source(source, move |(), _, host| {
            let dh = host.display.clone();
            host.client_compositor_state(&client)
                .blocker_cleared(host, &dh);
            Ok(())
        });
        if let Err(e) = &inserted {
            warn!(error = %e.error, "cannot wait on a buffer's fence");
        }
        inserted.is_ok()
    }
}

impl<S: Shell + 'static> DmabufHandler for Host<S> {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dmabuf_state
    }

    /// Imports the buffer as it is created, so a client whose buffer cannot
    /// be drawn learns now (and can try another format or modifier) rather
    /// than showing nothing later.
    fn dmabuf_imported(
        &mut self,
        _global: &DmabufGlobal,
        dmabuf: Dmabuf,
        notifier: ImportNotifier,
    ) {
        // The nested window never offered the global.
        let Backend::Kms(kms) = &mut self.backend else {
            return notifier.failed();
        };
        match kms.check_dmabuf(&dmabuf) {
            Ok(()) => {
                let _ = notifier.successful::<Self>();
            }
            Err(e) => {
                warn!(error = %e, format = ?dmabuf.format(), "cannot import a client's dma-buf");
                notifier.failed();
            }
        }
    }
}

impl<S: Shell + 'static> DrmSyncobjHandler for Host<S> {
    fn drm_syncobj_state(&mut self) -> Option<&mut DrmSyncobjState> {
        self.syncobj_state.as_mut()
    }
}

delegate_dmabuf!(@<S: Shell + 'static> Host<S>);
delegate_drm_syncobj!(@<S: Shell + 'static> Host<S>);
