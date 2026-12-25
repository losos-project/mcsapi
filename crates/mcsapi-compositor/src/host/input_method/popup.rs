//! The input method's popup surface: where it goes, and its protocol object.

use smithay::{
    desktop::{WindowSurfaceType, layer_map_for_output, utils::bbox_from_surface_tree},
    reexports::{
        wayland_protocols_misc::zwp_input_method_v2::server::zwp_input_popup_surface_v2::{
            self, ZwpInputPopupSurfaceV2,
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, backend::ClientId,
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point, Rectangle},
};

use super::super::Host;
use crate::Shell;

impl<S: Shell + 'static> Host<S> {
    /// The origin of a toplevel or layer surface, wherever it is shown.
    fn surface_origin(&self, surface: &WlSurface) -> Option<Point<i32, Logical>> {
        if let Some(window) = self
            .space
            .elements()
            .find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface))
        {
            return self.space.element_location(window);
        }
        let map = layer_map_for_output(&self.output);
        let layer = map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)?;
        map.layer_geometry(layer).map(|g| g.loc)
    }

    /// Puts the popups under the field's cursor, or above it where they
    /// would run off the bottom, and tells them where the cursor is.
    pub(in crate::host) fn place_input_popups(&mut self) {
        let anchor = self.text_inputs.field().and_then(|(_, surface, field)| {
            let origin = self.surface_origin(surface)?;
            let cursor = field.cursor.unwrap_or_default();
            Some(Rectangle::new(origin + cursor.loc, cursor.size))
        });
        let screen = self.backend.size();
        let Some(im) = &mut self.input_method.im else {
            return;
        };
        for popup in &mut im.popups {
            let Some(anchor) = anchor.filter(|_| im.active.is_some()) else {
                popup.at = None;
                continue;
            };
            let size = bbox_from_surface_tree(&popup.surface, (0, 0)).size;
            let below = anchor.loc.y + anchor.size.h;
            let y = if below + size.h > screen.h && anchor.loc.y >= size.h {
                anchor.loc.y - size.h
            } else {
                below
            };
            let x = anchor.loc.x.min(screen.w - size.w).max(0);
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
    pub(in crate::host) fn input_popup_commit(&mut self, surface: &WlSurface) {
        let ours = self
            .input_method
            .im
            .as_ref()
            .is_some_and(|im| im.popups.iter().any(|p| &p.surface == surface));
        if ours {
            self.place_input_popups();
        }
    }
}

impl<S: Shell + 'static> Dispatch<ZwpInputPopupSurfaceV2, ()> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        _popup: &ZwpInputPopupSurfaceV2,
        _request: zwp_input_popup_surface_v2::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        // Destroy is its only request, handled in `destroyed`.
    }

    fn destroyed(host: &mut Self, _client: ClientId, popup: &ZwpInputPopupSurfaceV2, _data: &()) {
        if let Some(im) = &mut host.input_method.im {
            im.popups.retain(|p| &p.object != popup);
        }
    }
}
