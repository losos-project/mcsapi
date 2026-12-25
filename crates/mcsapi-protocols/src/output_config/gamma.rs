//! `zwlr_gamma_control_manager_v1`: the gamma ramp, one client at a time.

use super::{OutputConfig, OutputConfigHandler};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
};

use smithay::reexports::{
    wayland_protocols_wlr::gamma_control::v1::server::{
        zwlr_gamma_control_manager_v1::{self, ZwlrGammaControlManagerV1},
        zwlr_gamma_control_v1::{self, ZwlrGammaControlV1},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, backend::ClientId,
    },
};
use tracing::warn;

impl<D: OutputConfigHandler> GlobalDispatch<ZwlrGammaControlManagerV1, (), D> for OutputConfig {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrGammaControlManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrGammaControlManagerV1, (), D> for OutputConfig {
    fn request(
        host: &mut D,
        _client: &Client,
        _manager: &ZwlrGammaControlManagerV1,
        request: zwlr_gamma_control_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        if let zwlr_gamma_control_manager_v1::Request::GetGammaControl { id, .. } = request {
            let control = data_init.init(id, ());
            // One client at a time, and only where there is a ramp.
            match host.gamma_size() {
                Some(size) if host.output_config().gamma.is_none() => {
                    control.gamma_size(size);
                    host.output_config().gamma = Some(control);
                }
                _ => control.failed(),
            }
        }
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrGammaControlV1, (), D> for OutputConfig {
    fn request(
        host: &mut D,
        _client: &Client,
        control: &ZwlrGammaControlV1,
        request: zwlr_gamma_control_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        let zwlr_gamma_control_v1::Request::SetGamma { fd } = request else {
            return;
        };
        if host.output_config().gamma.as_ref() != Some(control) {
            return;
        }
        let Some(size) = host.gamma_size() else {
            return;
        };
        // Three ramps of `size` 16-bit entries, from the file's start.
        let mut bytes = vec![0; 3 * size as usize * 2];
        let mut file = File::from(fd);
        let read = file
            .seek(SeekFrom::Start(0))
            .and_then(|_| file.read_exact(&mut bytes));
        if read.is_err() {
            control.post_error(
                zwlr_gamma_control_v1::Error::InvalidGamma,
                "the gamma ramps could not be read",
            );
            return;
        }
        let ramp: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&b| u16::from_ne_bytes(b))
            .collect();
        if let Err(e) = host.set_gamma(Some(&ramp)) {
            warn!(error = %e, "cannot set the gamma ramp");
            host.output_config().gamma = None;
            control.failed();
        }
    }

    fn destroyed(host: &mut D, _client: ClientId, control: &ZwlrGammaControlV1, _data: &()) {
        if host.output_config().gamma.as_ref() == Some(control) {
            host.output_config().gamma = None;
            if let Err(e) = host.set_gamma(None) {
                warn!(error = %e, "cannot put the gamma ramp back");
            }
        }
    }
}
