//! `xdg_activation_v1`: tokens, and the windows they bring forward.

use std::time::Duration;

use smithay::{
    delegate_xdg_activation,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::xdg_activation::{
        XdgActivationHandler, XdgActivationState, XdgActivationToken, XdgActivationTokenData,
    },
};

use super::{super::Host, Toplevels};
use mcsapi_shell::Shell;

/// How long an activation token stays usable: long enough for a slow app to
/// start and map its window.
const TOKEN_LIFETIME: Duration = Duration::from_secs(30);

impl Toplevels {
    /// A fresh token for a program the compositor launches.
    pub(in crate::host) fn launch_token(&mut self) -> String {
        self.prune();
        let (token, _) = self.activation.create_external_token(None);
        token.as_str().to_owned()
    }

    fn prune(&mut self) {
        self.activation
            .retain_tokens(|_, data| data.timestamp.elapsed() < TOKEN_LIFETIME);
    }
}

impl<S: Shell + 'static> XdgActivationHandler for Host<S> {
    fn activation_state(&mut self) -> &mut XdgActivationState {
        &mut self.toplevels.activation
    }

    /// Only the client that has the keyboard may hand out tokens: it is the
    /// one the user is working in, so whatever it asks to bring forward is
    /// what the user just asked for. The shell knows of others the user
    /// turned to.
    fn token_created(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData) -> bool {
        self.toplevels.prune();
        let focused = self
            .keyboard_surface
            .as_ref()
            .and_then(Resource::client)
            .map(|c| c.id());
        if focused.is_some() && focused == data.client_id {
            return true;
        }
        data.client_id
            .and_then(|client| self.process_at(client))
            .is_some_and(|process| self.shell.may_come_forward(process))
    }

    fn request_activation(
        &mut self,
        token: XdgActivationToken,
        data: XdgActivationTokenData,
        surface: WlSurface,
    ) {
        self.toplevels.activation.remove_token(&token);
        if data.timestamp.elapsed() >= TOKEN_LIFETIME {
            return;
        }
        if let Some((id, _)) = self.wayland_window_of(&surface) {
            self.shell.activate(id);
            return;
        }
        let unmapped = self
            .unmanaged
            .iter()
            .any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == &surface));
        if unmapped && !self.toplevels.pending_activation.contains(&surface) {
            self.toplevels.pending_activation.push(surface);
        }
    }
}

delegate_xdg_activation!(@<S: Shell + 'static> Host<S>);
