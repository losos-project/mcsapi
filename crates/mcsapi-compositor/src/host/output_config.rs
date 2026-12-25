//! The display, for tools from other projects:
//!
//! - `zwlr_output_manager_v1` (wlr-randr, kanshi, nwg-displays) lists the
//!   one output with its current mode, position, scale and adaptive sync.
//!   A configuration that keeps all of that succeeds; one that changes it
//!   fails, since the mode is the display's preferred one on the bare seat
//!   and the window's size nested, and there is no other output to place.
//! - `zwlr_output_power_manager_v1` (wlopm, swayidle) turns the display
//!   off and on: on the bare seat its planes are disabled and DPMS goes
//!   off; nested, the window keeps the last frame. No frame is drawn while
//!   it is off, so clients get no frame callbacks.
//! - `zwlr_gamma_control_manager_v1` (gammastep, wlsunset) sets the CRTC's
//!   gamma ramp on the bare seat, one client at a time, and puts the old
//!   ramp back when that client lets go. Nested there is no ramp to set,
//!   and the control fails at once.
//!
//! Sandboxed clients see none of them.

use smithay::reexports::{
    wayland_protocols_wlr::{
        gamma_control::v1::server::{
            zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1,
            zwlr_gamma_control_v1::ZwlrGammaControlV1,
        },
        output_management::v1::server::zwlr_output_manager_v1::ZwlrOutputManagerV1,
        output_power_management::v1::server::{
            zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1,
            zwlr_output_power_v1::ZwlrOutputPowerV1,
        },
    },
    wayland_server::DisplayHandle,
};

use self::heads::{Head, Mode};
use super::Host;
use crate::Shell;

mod change;
mod configuration;
mod gamma;
mod heads;
mod power;

pub(super) struct OutputConfig {
    heads: Vec<Head>,
    /// What clients were last told; a configuration for an older serial is
    /// cancelled.
    mode: Option<Mode>,
    vrr: bool,
    serial: u32,
    powers: Vec<ZwlrOutputPowerV1>,
    /// Whether the display is on.
    pub(super) powered: bool,
    gamma: Option<ZwlrGammaControlV1>,
}

impl OutputConfig {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        dh.create_global::<Host<S>, ZwlrOutputManagerV1, ()>(4, ());
        dh.create_global::<Host<S>, ZwlrOutputPowerManagerV1, ()>(1, ());
        dh.create_global::<Host<S>, ZwlrGammaControlManagerV1, ()>(1, ());
        Self {
            heads: Vec::new(),
            mode: None,
            vrr: false,
            serial: 1,
            powers: Vec::new(),
            powered: true,
            gamma: None,
        }
    }
}
