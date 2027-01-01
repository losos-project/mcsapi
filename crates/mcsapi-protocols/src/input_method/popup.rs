//! The input method's popup surface: where it goes, and its protocol object.

use super::{InputMethod, InputMethodHandler};
use smithay::{
    desktop::utils::bbox_from_surface_tree,
    reexports::{
        wayland_protocols_misc::zwp_input_method_v2::server::zwp_input_popup_surface_v2::{
            self, ZwpInputPopupSurfaceV2,
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, backend::ClientId,
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Point, Rectangle},
};

impl InputMethod {
    /// Puts the popups under the field's cursor, or above it where they
    /// would run off the bottom, and tells them where the cursor is.
    pub fn place_popups<D: InputMethodHandler>(host: &mut D) {
        let field = host
            .text_inputs()
            .field()
            .map(|(_, surface, field)| (surface.clone(), field.cursor.unwrap_or_default()));
        let anchor = field.and_then(|(surface, cursor)| {
            let origin = host.surface_origin(&surface)?;
            Some(Rectangle::new(origin + cursor.loc, cursor.size))
        });
        let screen = anchor.map_or_default(|anchor| host.area_at(anchor.loc));
        let Some(im) = &mut host.input_method().im else {
            return;
        };
        for popup in &mut im.popups {
            let Some(anchor) = anchor.filter(|_| im.active.is_some()) else {
                popup.at = None;
                continue;
            };
            let size = bbox_from_surface_tree(&popup.surface, (0, 0)).size;
            let below = anchor.loc.y + anchor.size.h;
            let y = if below + size.h > screen.loc.y + screen.size.h
                && anchor.loc.y - screen.loc.y >= size.h
            {
                anchor.loc.y - size.h
            } else {
                below
            };
            let right = screen.loc.x + screen.size.w - size.w;
            let x = anchor.loc.x.min(right).max(screen.loc.x);
            let at = Point::from((x, y));
            popup.at = Some(at);
            let relative = Rectangle::new(anchor.loc - at, anchor.size);
            if popup.sent != Some(relative) {
                popup.sent = Some(relative);
                popup.object.text_input_rectangle(
                    relative.loc.x,
                    relative.loc.y,
                    relative.size.w,
                    relative.size.h,
                );
            }
        }
    }

    /// Places popups again after one of them commits a new size.
    pub fn popup_committed<D: InputMethodHandler>(host: &mut D, surface: &WlSurface) {
        let ours = host
            .input_method()
            .im
            .as_ref()
            .is_some_and(|im| im.popups.iter().any(|p| &p.surface == surface));
        if ours {
            Self::place_popups(host);
        }
    }
}

impl<D: InputMethodHandler> Dispatch<ZwpInputPopupSurfaceV2, (), D> for InputMethod {
    fn request(
        _host: &mut D,
        _client: &Client,
        _popup: &ZwpInputPopupSurfaceV2,
        _request: zwp_input_popup_surface_v2::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // Destroy is its only request, handled in `destroyed`.
    }

    fn destroyed(host: &mut D, _client: ClientId, popup: &ZwpInputPopupSurfaceV2, _data: &()) {
        if let Some(im) = &mut host.input_method().im {
            im.popups.retain(|p| &p.object != popup);
        }
    }
}
