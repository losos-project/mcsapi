//! `wp_pointer_warp_v1`: moving the pointer within the surface that has it.

use smithay::{
    reexports::{
        wayland_protocols::wp::pointer_warp::v1::server::wp_pointer_warp_v1::{
            self, WpPointerWarpV1,
        },
        wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New},
    },
    utils::{Logical, Point, Serial},
};

use super::super::Host;
use mcsapi_shell::Shell;

impl<S: Shell + 'static> GlobalDispatch<WpPointerWarpV1, ()> for Host<S> {
    fn bind(
        _state: &mut Self,
        _handle: &DisplayHandle,
        _client: &Client,
        resource: New<WpPointerWarpV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }
}

impl<S: Shell + 'static> Dispatch<WpPointerWarpV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        _object: &WpPointerWarpV1,
        request: wp_pointer_warp_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        let wp_pointer_warp_v1::Request::WarpPointer {
            surface,
            x,
            y,
            serial,
            ..
        } = request
        else {
            return;
        };
        // Only within the surface that has the pointer, answering the enter
        // it got: a client cannot pull the pointer onto itself.
        let Some(pointer) = host.seat.get_pointer() else {
            return;
        };
        if pointer.last_enter() != Some(Serial::from(serial)) {
            return;
        }
        let Some((_, origin)) = host
            .surface_under_pointer_focus(&pointer)
            .filter(|(s, _)| *s == surface)
        else {
            return;
        };
        // Nor off what its window shows, or onto what covers it.
        let to = origin + Point::<f64, Logical>::from((x, y));
        let shown = host.shown_part(&surface, origin);
        if !shown.is_some_and(|part| part.contains(to)) || !host.place_pointer(&surface, to) {
            return;
        }
        let time = host.now_ms();
        host.pointer_motion(time);
    }
}
