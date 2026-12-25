//! `wl_compositor` and `wl_shm`: surfaces, what they commit and the buffers.

use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor, delegate_shm,
    desktop::PopupKind,
    reexports::wayland_server::{
        Client,
        protocol::{wl_buffer, wl_surface::WlSurface},
    },
    wayland::{
        buffer::BufferHandler,
        compositor::{
            CompositorClientState, CompositorHandler, CompositorState, get_parent,
            is_sync_subsurface,
        },
        shm::{ShmHandler, ShmState},
    },
};

#[cfg(feature = "kms")]
use smithay::wayland::compositor::add_pre_commit_hook;

use super::{Host, client::ClientState};
use mcsapi_protocols::input_method::InputMethod;
use mcsapi_shell::Shell;

impl<S: Shell> BufferHandler for Host<S> {
    fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {}
}

impl<S: Shell + 'static> CompositorHandler for Host<S> {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.globals.compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<ClientState>()
            .expect("every client is inserted with ClientState")
            .compositor_state
    }

    #[cfg(feature = "kms")]
    fn new_surface(&mut self, surface: &WlSurface) {
        // Without the dma-buf global no buffer can carry a fence.
        if self.dmabuf_global.is_some() {
            add_pre_commit_hook::<Self, _>(surface, |host, _, surface| {
                host.wait_for_buffer(surface);
            });
        }
    }

    fn commit(&mut self, surface: &WlSurface) {
        // Also reached outside a client's dispatch, when a commit that
        // waited on its buffer's fences or a commit timer is applied.
        self.redraw.requested = true;
        on_commit_buffer_handler::<Self>(surface);
        #[cfg(feature = "kms")]
        if !is_sync_subsurface(surface) {
            self.copy_from_the_gpu(surface);
        }
        if !is_sync_subsurface(surface) {
            let mut root = surface.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            if let Some((_, window)) = self.wayland_window_of(&root) {
                window.on_commit();
            } else if let Some(layer) = self
                .panels
                .layers
                .iter()
                .find(|l| l.window.toplevel().is_some_and(|t| t.wl_surface() == &root))
            {
                layer.window.on_commit();
            } else {
                self.waiting_committed(&root);
            }
        }
        self.manage_on_first_commit(surface);
        self.icon_committed(surface);
        self.size_committed(surface);
        self.wlr_commit(surface);
        InputMethod::popup_committed(self, surface);
        self.popups.commit(surface);
        if let Some(PopupKind::Xdg(popup)) = self.popups.find_popup(surface)
            && !popup.is_initial_configure_sent()
        {
            let _ = popup.send_configure();
        }
    }
}

impl<S: Shell> ShmHandler for Host<S> {
    fn shm_state(&self) -> &ShmState {
        &self.globals.shm
    }
}

delegate_compositor!(@<S: Shell + 'static> Host<S>);
delegate_shm!(@<S: Shell + 'static> Host<S>);
