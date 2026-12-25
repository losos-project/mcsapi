//! `zwlr_output_power_manager_v1`: the display off and on.

use smithay::reexports::{
    wayland_protocols_wlr::output_power_management::v1::server::{
        zwlr_output_power_manager_v1::{self, ZwlrOutputPowerManagerV1},
        zwlr_output_power_v1::{self, ZwlrOutputPowerV1},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, WEnum,
        backend::ClientId,
    },
};

use super::super::{Host, security::unsandboxed};
use crate::Shell;

#[cfg(feature = "kms")]
use super::super::Backend;

impl<S: Shell + 'static> Host<S> {
    /// Turns the display off or on.
    fn set_power(&mut self, on: bool) {
        if self.output_config.powered == on {
            return;
        }
        self.output_config.powered = on;
        // What the screen showed while off is not trusted to be there.
        self.dirty = true;
        #[cfg(feature = "kms")]
        if let Backend::Kms(k) = &mut self.backend {
            k.set_power(on);
        }
        let mode = if on {
            zwlr_output_power_v1::Mode::On
        } else {
            zwlr_output_power_v1::Mode::Off
        };
        for power in &self.output_config.powers {
            power.mode(mode);
        }
    }
}

impl<S: Shell + 'static> GlobalDispatch<ZwlrOutputPowerManagerV1, ()> for Host<S> {
    fn bind(
        _host: &mut Self,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrOutputPowerManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrOutputPowerManagerV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        _manager: &ZwlrOutputPowerManagerV1,
        request: zwlr_output_power_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        // There is one output, so the output argument needs no lookup.
        if let zwlr_output_power_manager_v1::Request::GetOutputPower { id, .. } = request {
            let power = data_init.init(id, ());
            power.mode(if host.output_config.powered {
                zwlr_output_power_v1::Mode::On
            } else {
                zwlr_output_power_v1::Mode::Off
            });
            host.output_config.powers.push(power);
        }
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrOutputPowerV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        power: &ZwlrOutputPowerV1,
        request: zwlr_output_power_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        if let zwlr_output_power_v1::Request::SetMode { mode } = request {
            match mode {
                WEnum::Value(mode) => host.set_power(mode == zwlr_output_power_v1::Mode::On),
                WEnum::Unknown(_) => power.post_error(
                    zwlr_output_power_v1::Error::InvalidMode,
                    "unknown power mode",
                ),
            }
        }
    }

    fn destroyed(host: &mut Self, _client: ClientId, power: &ZwlrOutputPowerV1, _data: &()) {
        host.output_config.powers.retain(|p| p != power);
    }
}
