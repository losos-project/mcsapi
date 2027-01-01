//! The display, for tools from other projects:
//!
//! - `zwlr_output_manager_v1` (wlr-randr, kanshi, nwg-displays) lists the
//!   main display with its mode, position, scale and adaptive sync. A
//!   configuration that keeps all of that succeeds; one that changes it
//!   fails, since the desktop's own settings arrange the displays.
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

use std::sync::Mutex;

use smithay::{
    reexports::{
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
        wayland_server::{Dispatch, DisplayHandle, GlobalDispatch},
    },
    utils::{Logical, Point},
};

use self::heads::Head;
pub use self::{change::HeadChange, configuration::Pending, heads::Mode};
use crate::ProtocolHost;

mod change;
mod configuration;
mod gamma;
mod heads;
mod power;

/// A host whose display the tools may read and change.
pub trait OutputConfigHandler:
    ProtocolHost
    + GlobalDispatch<ZwlrOutputManagerV1, ()>
    + Dispatch<ZwlrOutputManagerV1, ()>
    + Dispatch<ZwlrOutputConfigurationV1, Mutex<Pending>>
    + Dispatch<ZwlrOutputConfigurationHeadV1, Mutex<HeadChange>>
    + Dispatch<ZwlrOutputHeadV1, ()>
    + Dispatch<ZwlrOutputModeV1, Mode>
    + GlobalDispatch<ZwlrOutputPowerManagerV1, ()>
    + Dispatch<ZwlrOutputPowerManagerV1, ()>
    + Dispatch<ZwlrOutputPowerV1, ()>
    + GlobalDispatch<ZwlrGammaControlManagerV1, ()>
    + Dispatch<ZwlrGammaControlManagerV1, ()>
    + Dispatch<ZwlrGammaControlV1, ()>
{
    /// What the tools were told.
    fn output_config(&mut self) -> &mut OutputConfig;

    /// Whether adaptive sync is on.
    fn vrr(&self) -> bool;

    /// Turns the display off or on; called when that changes.
    fn power_display(&mut self, on: bool);

    /// The display's gamma ramp size, where it has one.
    fn gamma_size(&self) -> Option<u32>;

    /// Sets the gamma ramp, or puts the original back with `None`.
    ///
    /// # Errors
    ///
    /// When the display has no ramp, or refuses this one.
    fn set_gamma(&mut self, ramp: Option<&[u16]>) -> std::io::Result<()>;
}

/// The display as its tools see it.
pub struct OutputConfig {
    heads: Vec<Head>,
    /// What clients were last told; a configuration for an older serial is
    /// cancelled.
    mode: Option<Mode>,
    at: Point<i32, Logical>,
    vrr: bool,
    serial: u32,
    powers: Vec<ZwlrOutputPowerV1>,
    /// Whether the display is on.
    powered: bool,
    gamma: Option<ZwlrGammaControlV1>,
}

impl OutputConfig {
    /// Offers the globals.
    #[must_use]
    pub fn new<D: OutputConfigHandler>(dh: &DisplayHandle) -> Self {
        dh.create_global::<D, ZwlrOutputManagerV1, ()>(4, ());
        dh.create_global::<D, ZwlrOutputPowerManagerV1, ()>(1, ());
        dh.create_global::<D, ZwlrGammaControlManagerV1, ()>(1, ());
        Self {
            heads: Vec::new(),
            mode: None,
            at: Point::default(),
            vrr: false,
            serial: 1,
            powers: Vec::new(),
            powered: true,
            gamma: None,
        }
    }

    /// Whether the display is on.
    #[must_use]
    pub fn powered(&self) -> bool {
        self.powered
    }
}
