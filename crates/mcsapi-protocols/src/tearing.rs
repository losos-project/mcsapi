//! `wp_tearing_control_v1`: a surface's wish to tear rather than wait.

use std::sync::{Mutex, PoisonError};

use crate::ProtocolHost;
use smithay::{
    reexports::{
        wayland_protocols::wp::tearing_control::v1::server::{
            wp_tearing_control_manager_v1::{self, WpTearingControlManagerV1},
            wp_tearing_control_v1::{self, PresentationHint, WpTearingControlV1},
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, Weak,
            backend::ClientId, protocol::wl_surface::WlSurface,
        },
    },
    wayland::compositor::{Cacheable, with_states},
};

/// A surface's tearing hint (`wp_tearing_control_v1`), double-buffered like
/// the rest of its state: `true` once a commit carried `async`.
#[derive(Clone, Copy, Debug, Default)]
struct TearingCachedState {
    tearing: bool,
}

impl Cacheable for TearingCachedState {
    fn commit(&mut self, _dh: &DisplayHandle) -> Self {
        *self
    }

    fn merge_into(self, into: &mut Self, _dh: &DisplayHandle) {
        *into = self;
    }
}

/// Marks a surface that has a tearing control object, which the protocol
/// allows only one of.
#[derive(Default)]
struct HasTearingControl(Mutex<bool>);

/// A host that clients may tell a surface can tear.
pub trait TearingHandler:
    ProtocolHost
    + GlobalDispatch<WpTearingControlManagerV1, ()>
    + Dispatch<WpTearingControlManagerV1, ()>
    + Dispatch<WpTearingControlV1, Weak<WlSurface>>
{
}

/// The protocol, whose state is kept on the surfaces.
pub struct Tearing;

impl Tearing {
    /// Offers the global.
    pub fn offer<D: TearingHandler>(dh: &DisplayHandle) {
        dh.create_global::<D, WpTearingControlManagerV1, ()>(1, ());
    }
}

impl<D: TearingHandler> GlobalDispatch<WpTearingControlManagerV1, (), D> for Tearing {
    fn bind(
        _state: &mut D,
        _handle: &DisplayHandle,
        _client: &Client,
        resource: New<WpTearingControlManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(resource, ());
    }
}

impl<D: TearingHandler> Dispatch<WpTearingControlManagerV1, (), D> for Tearing {
    fn request(
        _state: &mut D,
        _client: &Client,
        manager: &WpTearingControlManagerV1,
        request: wp_tearing_control_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        match request {
            wp_tearing_control_manager_v1::Request::GetTearingControl { id, surface } => {
                let taken = with_states(&surface, |states| {
                    states
                        .data_map
                        .insert_if_missing_threadsafe(HasTearingControl::default);
                    let flag = states
                        .data_map
                        .get::<HasTearingControl>()
                        .expect("inserted above");
                    let mut flag = flag.0.lock().unwrap_or_else(PoisonError::into_inner);
                    std::mem::replace(&mut *flag, true)
                });
                if taken {
                    manager.post_error(
                        wp_tearing_control_manager_v1::Error::TearingControlExists,
                        "the surface already has a tearing control object",
                    );
                    return;
                }
                data_init.init(id, surface.downgrade());
            }
            wp_tearing_control_manager_v1::Request::Destroy => {}
            _ => {}
        }
    }
}

impl<D: TearingHandler> Dispatch<WpTearingControlV1, Weak<WlSurface>, D> for Tearing {
    fn request(
        _state: &mut D,
        _client: &Client,
        _object: &WpTearingControlV1,
        request: wp_tearing_control_v1::Request,
        surface: &Weak<WlSurface>,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // Inert once the surface is gone.
        let Ok(surface) = surface.upgrade() else {
            return;
        };
        let tearing = match request {
            wp_tearing_control_v1::Request::SetPresentationHint { hint } => {
                matches!(hint.into_result(), Ok(PresentationHint::Async))
            }
            // Destroying the object reverts to vsync on the next commit.
            wp_tearing_control_v1::Request::Destroy => false,
            _ => return,
        };
        with_states(&surface, |states| {
            states
                .cached_state
                .get::<TearingCachedState>()
                .pending()
                .tearing = tearing;
        });
    }

    fn destroyed(
        _state: &mut D,
        _client: ClientId,
        _object: &WpTearingControlV1,
        surface: &Weak<WlSurface>,
    ) {
        // A new object may be created for the surface once this one is gone.
        if let Ok(surface) = surface.upgrade() {
            with_states(&surface, |states| {
                if let Some(flag) = states.data_map.get::<HasTearingControl>() {
                    *flag.0.lock().unwrap_or_else(PoisonError::into_inner) = false;
                }
            });
        }
    }
}
