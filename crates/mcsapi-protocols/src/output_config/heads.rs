//! `zwlr_output_manager_v1`: the output as each client is shown it.

use super::{OutputConfig, OutputConfigHandler};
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

/// The mode an output-management client is told about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    pub(super) width: i32,
    pub(super) height: i32,
    /// Millihertz.
    pub(super) refresh: i32,
}

/// One output-management client's view of the output.
pub(super) struct Head {
    pub(super) manager: ZwlrOutputManagerV1,
    pub(super) resource: ZwlrOutputHeadV1,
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
fn announce_mode<D: OutputConfigHandler>(
    dh: &DisplayHandle,
    client: &Client,
    head: &ZwlrOutputHeadV1,
    mode: Mode,
) -> Option<ZwlrOutputModeV1> {
    let object = client
        .create_resource::<ZwlrOutputModeV1, _, D>(dh, head.version(), mode)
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

impl OutputConfig {
    /// Tells output-management clients when the mode, position or
    /// adaptive sync changed (the desktop arranged the displays anew, or
    /// the nested window was resized).
    pub fn update<D: OutputConfigHandler>(host: &mut D) {
        let (mode, vrr) = (current_mode(host.output()), host.vrr());
        let at = host.output().current_location();
        let dh = host.display().clone();
        let config = host.output_config();
        if config.mode == Some(mode) && config.at == at && config.vrr == vrr {
            return;
        }
        let mode_changed = config.mode.is_some_and(|m| m != mode);
        config.mode = Some(mode);
        config.at = at;
        config.vrr = vrr;
        config.serial = config.serial.wrapping_add(1);
        for head in &mut config.heads {
            let Some(client) = head.manager.client() else {
                continue;
            };
            if mode_changed
                && let Some(new) = announce_mode::<D>(&dh, &client, &head.resource, mode)
            {
                std::mem::replace(&mut head.mode, new).finished();
            }
            head.resource.position(at.x, at.y);
            if head.resource.version() >= 4 {
                head.resource.adaptive_sync(adaptive_sync(vrr));
            }
            head.manager.done(config.serial);
        }
    }
}

impl<D: OutputConfigHandler> GlobalDispatch<ZwlrOutputManagerV1, (), D> for OutputConfig {
    fn bind(
        host: &mut D,
        dh: &DisplayHandle,
        client: &Client,
        resource: New<ZwlrOutputManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        let manager = data_init.init(resource, ());
        let Ok(head) = client.create_resource::<ZwlrOutputHeadV1, _, D>(dh, manager.version(), ())
        else {
            return;
        };
        manager.head(&head);
        let output = host.output();
        head.name(output.name());
        head.description(output.description());
        let physical = output.physical_properties();
        if physical.size.w > 0 && physical.size.h > 0 {
            head.physical_size(physical.size.w, physical.size.h);
        }
        let mode = current_mode(output);
        let Some(mode_object) = announce_mode::<D>(dh, client, &head, mode) else {
            return;
        };
        head.enabled(1);
        let at = output.current_location();
        head.position(at.x, at.y);
        head.transform(Transform::Normal);
        head.scale(1.0);
        if head.version() >= 2 {
            head.make(physical.make);
            head.model(physical.model);
        }
        let vrr = host.vrr();
        if head.version() >= 4 {
            head.adaptive_sync(adaptive_sync(vrr));
        }
        let config = host.output_config();
        config.mode.get_or_insert(mode);
        config.at = at;
        config.vrr = vrr;
        manager.done(config.serial);
        config.heads.push(Head {
            manager,
            resource: head,
            mode: mode_object,
        });
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputHeadV1, (), D> for OutputConfig {
    fn request(
        _host: &mut D,
        _client: &Client,
        _head: &ZwlrOutputHeadV1,
        _request: zwlr_output_head_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // Release is its only request.
    }
}

impl<D: OutputConfigHandler> Dispatch<ZwlrOutputModeV1, Mode, D> for OutputConfig {
    fn request(
        _host: &mut D,
        _client: &Client,
        _mode: &ZwlrOutputModeV1,
        _request: zwlr_output_mode_v1::Request,
        _data: &Mode,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // Release is its only request.
    }
}
