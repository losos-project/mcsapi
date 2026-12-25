//! The display's mode, power and gamma, for the tools that set them.

use std::sync::Mutex;

use mcsapi_protocols::output_config::{
    HeadChange, Mode, OutputConfig, OutputConfigHandler, Pending,
};
use mcsapi_shell::Shell;
use smithay::reexports::{
    wayland_protocols_wlr::{
        gamma_control::v1::server::{
            zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1,
            zwlr_gamma_control_v1::ZwlrGammaControlV1,
        },
        output_management::v1::server::{
            zwlr_output_configuration_head_v1::ZwlrOutputConfigurationHeadV1,
            zwlr_output_configuration_v1::ZwlrOutputConfigurationV1,
            zwlr_output_head_v1::ZwlrOutputHeadV1, zwlr_output_manager_v1::ZwlrOutputManagerV1,
            zwlr_output_mode_v1::ZwlrOutputModeV1,
        },
        output_power_management::v1::server::{
            zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1,
            zwlr_output_power_v1::ZwlrOutputPowerV1,
        },
    },
    wayland_server::{delegate_dispatch, delegate_global_dispatch},
};

use super::Host;

#[cfg(feature = "kms")]
use super::Backend;

impl<S: Shell + 'static> OutputConfigHandler for Host<S> {
    fn output_config(&mut self) -> &mut OutputConfig {
        &mut self.output_config
    }

    fn vrr(&self) -> bool {
        self.vrr
    }

    fn power_display(&mut self, on: bool) {
        // What the screen showed while off is not trusted to be there.
        self.redraw.dirty = true;
        match &mut self.backend {
            #[cfg(feature = "kms")]
            Backend::Kms(k) => k.set_power(on),
            _ => tracing::debug!(on, "a window has no display to power"),
        }
    }

    fn gamma_size(&self) -> Option<u32> {
        match &self.backend {
            #[cfg(feature = "kms")]
            Backend::Kms(k) => k.gamma_size(),
            _ => None,
        }
    }

    fn set_gamma(&mut self, ramp: Option<&[u16]>) -> std::io::Result<()> {
        match &mut self.backend {
            #[cfg(feature = "kms")]
            Backend::Kms(k) => k.set_gamma(ramp),
            _ => ramp.map_or(Ok(()), |_| Err(std::io::ErrorKind::Unsupported.into())),
        }
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputManagerV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputManagerV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputConfigurationV1: Mutex<Pending>] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputConfigurationHeadV1: Mutex<HeadChange>] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputHeadV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputModeV1: Mode] => OutputConfig);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputPowerManagerV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputPowerManagerV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrOutputPowerV1: ()] => OutputConfig);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrGammaControlManagerV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrGammaControlManagerV1: ()] => OutputConfig);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrGammaControlV1: ()] => OutputConfig);
