//! `zwlr_output_manager_v1`: the output as each client is shown it.

use smithay::{
    output::Output,
    reexports::{
        wayland_protocols_wlr::output_management::v1::server::{
            zwlr_output_head_v1::{self, AdaptiveSyncState, ZwlrOutputHeadV1},
            zwlr_output_manager_v1::ZwlrOutputManagerV1,
            zwlr_output_mode_v1::{self, ZwlrOutputModeV1},
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
            protocol::wl_output::Transform,
        },
    },
};

use super::super::{Host, security::unsandboxed};
use crate::Shell;

/// The mode an output-management client is told about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mode {
    pub(super) width: i32,
    pub(super) height: i32,
    /// Millihertz.
    pub(super) refresh: i32,
}

/// One output-management client's view of the output.
pub(super) struct Head {
    pub(super) manager: ZwlrOutputManagerV1,
    pub(super) head: ZwlrOutputHeadV1,
    pub(super) mode: ZwlrOutputModeV1,
}

pub(super) fn current_mode(output: &Output) -> Mode {
    let mode = output.current_mode();
    Mode {
        width: mode.map_or(0, |m| m.size.w),
        height: mode.map_or(0, |m| m.size.h),
        refresh: mode.map_or(0, |m| m.refresh),
    }
}

/// A mode object for `head`, sent its size and refresh.
fn announce_mode<S: Shell + 'static>(
    dh: &DisplayHandle,
    client: &Client,
    head: &ZwlrOutputHeadV1,
    mode: Mode,
) -> Option<ZwlrOutputModeV1> {
    let object = client
        .create_resource::<ZwlrOutputModeV1, _, Host<S>>(dh, head.version(), mode)
        .ok()?;
    head.mode(&object);
    object.size(mode.width, mode.height);
    if mode.refresh > 0 {
        object.refresh(mode.refresh);
    }
    object.preferred();
    head.current_mode(&object);
    Some(object)
}

fn adaptive_sync(vrr: bool) -> AdaptiveSyncState {
    if vrr {
        AdaptiveSyncState::Enabled
    } else {
        AdaptiveSyncState::Disabled
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Tells output-management clients when the mode or adaptive sync
    /// changed (the nested window was resized, or moved to another
    /// monitor).
    pub(in crate::host) fn update_output_heads(&mut self) {
        let mode = current_mode(&self.output);
        let config = &mut self.output_config;
        if config.mode == Some(mode) && config.vrr == self.vrr {
            return;
        }
        let mode_changed = config.mode.is_some_and(|m| m != mode);
        config.mode = Some(mode);
        config.vrr = self.vrr;
        config.serial = config.serial.wrapping_add(1);
        let dh = self.display.clone();
        for head in &mut config.heads {
            let Some(client) = head.manager.client() else {
                continue;
            };
            if mode_changed && let Some(new) = announce_mode::<S>(&dh, &client, &head.head, mode) {
                std::mem::replace(&mut head.mode, new).finished();
            }
            if head.head.version() >= 4 {
                head.head.adaptive_sync(adaptive_sync(self.vrr));
            }
            head.manager.done(config.serial);
        }
    }
}

impl<S: Shell + 'static> GlobalDispatch<ZwlrOutputManagerV1, ()> for Host<S> {
    fn bind(
        host: &mut Self,
        dh: &DisplayHandle,
        client: &Client,
        resource: New<ZwlrOutputManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        let manager = data_init.init(resource, ());
        let Ok(head) =
            client.create_resource::<ZwlrOutputHeadV1, _, Self>(dh, manager.version(), ())
        else {
            return;
        };
        manager.head(&head);
        let output = &host.output;
        head.name(output.name());
        head.description(output.description());
        let physical = output.physical_properties();
        if physical.size.w > 0 && physical.size.h > 0 {
            head.physical_size(physical.size.w, physical.size.h);
        }
        let mode = current_mode(output);
        let Some(mode_object) = announce_mode::<S>(dh, client, &head, mode) else {
            return;
        };
        head.enabled(1);
        head.position(0, 0);
        head.transform(Transform::Normal);
        head.scale(1.0);
        if head.version() >= 2 {
            head.make(physical.make);
            head.model(physical.model);
        }
        if head.version() >= 4 {
            head.adaptive_sync(adaptive_sync(host.vrr));
        }
        let config = &mut host.output_config;
        config.mode.get_or_insert(mode);
        config.vrr = host.vrr;
        manager.done(config.serial);
        config.heads.push(Head {
            manager,
            head,
            mode: mode_object,
        });
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrOutputHeadV1, ()> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        _head: &ZwlrOutputHeadV1,
        _request: zwlr_output_head_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        // Release is its only request.
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrOutputModeV1, Mode> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        _mode: &ZwlrOutputModeV1,
        _request: zwlr_output_mode_v1::Request,
        _data: &Mode,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        // Release is its only request.
    }
}
