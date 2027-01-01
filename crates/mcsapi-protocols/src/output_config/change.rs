//! What a configuration asks of the head.

use super::{OutputConfig, OutputConfigHandler};
use std::sync::{Mutex, PoisonError};

use smithay::reexports::{
    wayland_protocols_wlr::output_management::v1::server::{
        zwlr_output_configuration_head_v1::{self, ZwlrOutputConfigurationHeadV1},
        zwlr_output_head_v1::AdaptiveSyncState,
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, Resource, WEnum, protocol::wl_output::Transform,
    },
};

use super::heads::Mode;

/// What a configuration asks of the head; anything left unset keeps its
/// current value.
#[derive(Default)]
pub struct HeadChange {
    pub(super) mode: Option<Mode>,
    position: Option<(i32, i32)>,
    transform: Option<WEnum<Transform>>,
    scale: Option<f64>,
    pub(super) vrr: Option<bool>,
}

impl HeadChange {
    /// Whether this keeps the head as it is, the only configuration there
    /// is to apply.
    pub(super) fn keeps(&self, mode: Mode, at: (i32, i32), vrr: bool) -> bool {
        self.mode.is_none_or(|m| {
            (m.width, m.height) == (mode.width, mode.height)
                // Zero asks for any refresh; otherwise within a hertz.
                && (m.refresh == 0 || (m.refresh - mode.refresh).abs() < 1000)
        }) && self.position.is_none_or(|p| p == at)
            && self
                .transform
                .is_none_or(|t| t == WEnum::Value(Transform::Normal))
            && self.scale.is_none_or(|s| (s - 1.0).abs() < 0.001)
            && self.vrr.is_none_or(|v| v == vrr)
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputConfigurationHeadV1, Mutex<HeadChange>, D>
    for OutputConfig
{
    fn request(
        _host: &mut D,
        _client: &Client,
        head: &ZwlrOutputConfigurationHeadV1,
        request: zwlr_output_configuration_head_v1::Request,
        change: &Mutex<HeadChange>,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        use zwlr_output_configuration_head_v1::{Error, Request};
        let mut change = change.lock().unwrap_or_else(PoisonError::into_inner);
        let set = |head: &ZwlrOutputConfigurationHeadV1, already: bool, error: Error| {
            if already {
                head.post_error(error, "already set in this configuration");
            }
            !already
        };
        match request {
            Request::SetMode { mode } => {
                if set(head, change.mode.is_some(), Error::AlreadySet) {
                    change.mode = mode.data::<Mode>().copied();
                }
            }
            Request::SetCustomMode {
                width,
                height,
                refresh,
            } => {
                if width <= 0 || height <= 0 || refresh < 0 {
                    head.post_error(Error::InvalidCustomMode, "invalid custom mode");
                } else if set(head, change.mode.is_some(), Error::AlreadySet) {
                    change.mode = Some(Mode {
                        width,
                        height,
                        refresh,
                    });
                }
            }
            Request::SetPosition { x, y } => {
                if set(head, change.position.is_some(), Error::AlreadySet) {
                    change.position = Some((x, y));
                }
            }
            Request::SetTransform { transform } => {
                if set(head, change.transform.is_some(), Error::AlreadySet) {
                    change.transform = Some(transform);
                }
            }
            Request::SetScale { scale } => {
                if scale <= 0.0 {
                    head.post_error(Error::InvalidScale, "invalid scale");
                } else if set(head, change.scale.is_some(), Error::AlreadySet) {
                    change.scale = Some(scale);
                }
            }
            Request::SetAdaptiveSync { state }
                if set(head, change.vrr.is_some(), Error::AlreadySet) =>
            {
                change.vrr = Some(state == WEnum::Value(AdaptiveSyncState::Enabled));
            }
            _ => {}
        }
    }
}
