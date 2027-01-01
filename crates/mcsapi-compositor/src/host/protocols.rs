//! What the protocols of [`mcsapi_protocols`] need of the session, and the
//! two that only leave a hint on a surface.

use mcsapi::Geometry;
use mcsapi_protocols::{
    ProtocolHost,
    effects::{BackgroundEffects, BackgroundEffectsHandler},
    tearing::{Tearing, TearingHandler},
};
use mcsapi_shell::Shell;
use smithay::{
    output::Output,
    reexports::{
        wayland_protocols::{
            ext::background_effect::v1::server::{
                ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1,
                ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1,
            },
            wp::tearing_control::v1::server::{
                wp_tearing_control_manager_v1::WpTearingControlManagerV1,
                wp_tearing_control_v1::WpTearingControlV1,
            },
        },
        wayland_server::{
            Client, DisplayHandle, Weak, delegate_dispatch, delegate_global_dispatch,
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point},
};

use super::{Host, security::unsandboxed};

impl<S: Shell + 'static> ProtocolHost for Host<S> {
    fn display(&self) -> &DisplayHandle {
        &self.display
    }

    fn output(&self) -> &Output {
        &self.output
    }

    fn area_of(&self, output: &Output) -> Option<Geometry> {
        self.displays_area(output)
    }

    fn area_at(&self, point: Point<i32, Logical>) -> Geometry {
        self.displays.at(point.to_f64())
    }

    fn trusted(client: &Client) -> bool {
        unsandboxed(client)
    }
}

impl<S: Shell + 'static> BackgroundEffectsHandler for Host<S> {}
impl<S: Shell + 'static> TearingHandler for Host<S> {}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ExtBackgroundEffectManagerV1: ()] => BackgroundEffects);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtBackgroundEffectManagerV1: ()] => BackgroundEffects);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtBackgroundEffectSurfaceV1: Weak<WlSurface>] => BackgroundEffects);

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [WpTearingControlManagerV1: ()] => Tearing);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [WpTearingControlManagerV1: ()] => Tearing);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [WpTearingControlV1: Weak<WlSurface>] => Tearing);
