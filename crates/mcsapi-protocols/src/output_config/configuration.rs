//! A configuration a client builds, and whether it keeps the output as it is.

use super::{OutputConfig, OutputConfigHandler};
use std::sync::{Mutex, PoisonError};

use smithay::reexports::{
    wayland_protocols_wlr::output_management::v1::server::{
        zwlr_output_configuration_head_v1::ZwlrOutputConfigurationHeadV1,
        zwlr_output_configuration_v1::{self, ZwlrOutputConfigurationV1},
        zwlr_output_manager_v1::{self, ZwlrOutputManagerV1},
    },
    wayland_server::{Client, DataInit, Dispatch, DisplayHandle, Resource, backend::ClientId},
};

use super::{change::HeadChange, heads::current_mode};

/// The head's place in a configuration.
#[derive(Default)]
enum HeadChoice {
    /// The client has not said.
    #[default]
    Unset,
    /// Off.
    Disabled,
    /// On, with these changes.
    Enabled(ZwlrOutputConfigurationHeadV1),
}

/// A configuration being built: its serial, the head's place in it, and
/// whether it was applied or tested already.
#[derive(Default)]
pub struct Pending {
    serial: u32,
    head: HeadChoice,
    used: bool,
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputManagerV1, (), D> for OutputConfig {
    fn request(
        host: &mut D,
        _client: &Client,
        manager: &ZwlrOutputManagerV1,
        request: zwlr_output_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        match request {
            zwlr_output_manager_v1::Request::CreateConfiguration { id, serial } => {
                data_init.init(
                    id,
                    Mutex::new(Pending {
                        serial,
                        ..Pending::default()
                    }),
                );
            }
            zwlr_output_manager_v1::Request::Stop => {
                let config = host.output_config();
                if let Some(i) = config.heads.iter().position(|h| &h.manager == manager) {
                    let head = config.heads.remove(i);
                    head.mode.finished();
                    head.resource.finished();
                }
                manager.finished();
            }
            _ => {}
        }
    }

    fn destroyed(host: &mut D, _client: ClientId, manager: &ZwlrOutputManagerV1, _data: &()) {
        host.output_config().heads.retain(|h| &h.manager != manager);
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputConfigurationV1, Mutex<Pending>, D>
    for OutputConfig
{
    fn request(
        host: &mut D,
        _client: &Client,
        configuration: &ZwlrOutputConfigurationV1,
        request: zwlr_output_configuration_v1::Request,
        pending: &Mutex<Pending>,
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        let mut pending = pending.lock().unwrap_or_else(PoisonError::into_inner);
        let configured = |pending: &Pending| {
            let configured = !matches!(pending.head, HeadChoice::Unset);
            if configured {
                configuration.post_error(
                    zwlr_output_configuration_v1::Error::AlreadyConfiguredHead,
                    "the head is already in this configuration",
                );
            }
            configured
        };
        match request {
            zwlr_output_configuration_v1::Request::EnableHead { id, .. } => {
                if configured(&pending) {
                    return;
                }
                let head = data_init.init(id, Mutex::new(HeadChange::default()));
                pending.head = HeadChoice::Enabled(head);
            }
            zwlr_output_configuration_v1::Request::DisableHead { .. } => {
                if configured(&pending) {
                    return;
                }
                pending.head = HeadChoice::Disabled;
            }
            zwlr_output_configuration_v1::Request::Apply
            | zwlr_output_configuration_v1::Request::Test => {
                if std::mem::replace(&mut pending.used, true) {
                    configuration.post_error(
                        zwlr_output_configuration_v1::Error::AlreadyUsed,
                        "the configuration was already applied or tested",
                    );
                    return;
                }
                if pending.serial != host.output_config().serial {
                    configuration.cancelled();
                    return;
                }
                let head = match &pending.head {
                    HeadChoice::Unset => {
                        configuration.post_error(
                            zwlr_output_configuration_v1::Error::UnconfiguredHead,
                            "the head is not in this configuration",
                        );
                        return;
                    }
                    HeadChoice::Disabled => None,
                    HeadChoice::Enabled(head) => Some(head),
                };
                let mode = current_mode(host.output());
                let at = host.output().current_location();
                // The only display cannot be turned off this way (output
                // power does that), and nothing about it can change.
                let keeps = head
                    .and_then(|h| h.data::<Mutex<HeadChange>>())
                    .is_some_and(|c| {
                        c.lock().unwrap_or_else(PoisonError::into_inner).keeps(
                            mode,
                            at.into(),
                            host.vrr(),
                        )
                    });
                if keeps {
                    configuration.succeeded();
                } else {
                    configuration.failed();
                }
            }
            _ => {}
        }
    }
}
