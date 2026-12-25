//! `zwlr_output_power_manager_v1`: the display off and on.

use super::{OutputConfig, OutputConfigHandler};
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

impl OutputConfig {
    /// Turns the display off or on, and tells the tools that did not ask.
    fn set_power<D: OutputConfigHandler>(host: &mut D, on: bool) {
        if host.output_config().powered == on {
            return;
        }
        host.output_config().powered = on;
        host.power_display(on);
        let mode = if on {
            zwlr_output_power_v1::Mode::On
        } else {
            zwlr_output_power_v1::Mode::Off
        };
        for power in &host.output_config().powers {
            power.mode(mode);
        }
    }
}

impl<D: OutputConfigHandler> GlobalDispatch<ZwlrOutputPowerManagerV1, (), D> for OutputConfig {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrOutputPowerManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputPowerManagerV1, (), D> for OutputConfig {
    fn request(
        host: &mut D,
        _client: &Client,
        _manager: &ZwlrOutputPowerManagerV1,
        request: zwlr_output_power_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        // There is one output, so the output argument needs no lookup.
        if let zwlr_output_power_manager_v1::Request::GetOutputPower { id, .. } = request {
            let power = data_init.init(id, ());
            power.mode(if host.output_config().powered {
                zwlr_output_power_v1::Mode::On
            } else {
                zwlr_output_power_v1::Mode::Off
            });
            host.output_config().powers.push(power);
        }
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputPowerV1, (), D> for OutputConfig {
    fn request(
        host: &mut D,
        _client: &Client,
        power: &ZwlrOutputPowerV1,
        request: zwlr_output_power_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        if let zwlr_output_power_v1::Request::SetMode { mode } = request {
            match mode {
                WEnum::Value(mode) => Self::set_power(host, mode == zwlr_output_power_v1::Mode::On),
                WEnum::Unknown(_) => power.post_error(
                    zwlr_output_power_v1::Error::InvalidMode,
                    "unknown power mode",
                ),
            }
        }
    }

    fn destroyed(host: &mut D, _client: ClientId, power: &ZwlrOutputPowerV1, _data: &()) {
        host.output_config().powers.retain(|p| p != power);
    }
}
