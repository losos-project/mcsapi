//! What the compositor knows of each Wayland client.

use smithay::{
    reexports::wayland_server::{
        Resource,
        backend::{ClientData, ClientId, DisconnectReason},
        protocol::wl_surface::WlSurface,
    },
    wayland::compositor::CompositorClientState,
};

use super::Host;
use mcsapi_shell::{Role, Shell};

/// Per-client Wayland state.
#[derive(Default)]
pub(super) struct ClientState {
    pub(super) compositor_state: CompositorClientState,
    /// The role of a runtime client, fixed when the compositor created its
    /// connection; `None` for clients of the public socket.
    pub(super) role: Option<Role>,
    /// The sandbox a client connected through, which keeps it from the
    /// privileged globals (see `security`).
    pub(super) sandbox: Option<mcsapi_shell::Sandbox>,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

impl<S: Shell> Host<S> {
    /// The role a surface's client was started with, if it is a runtime
    /// client.
    pub(super) fn role_of(&self, surface: &WlSurface) -> Option<Role> {
        let client = self.display.get_client(surface.id()).ok()?;
        client.get_data::<ClientState>()?.role
    }
}

/// The sandbox `surface`'s client connected through, if it did.
pub(super) fn sandbox_of(surface: &WlSurface) -> Option<mcsapi_shell::Sandbox> {
    surface.client()?.get_data::<ClientState>()?.sandbox.clone()
}
