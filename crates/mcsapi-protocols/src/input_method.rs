//! `zwp_input_method_v2`: an input method client (fcitx5 for CJK and
//! compose, squeekboard as a phone keyboard) edits the focused text field
//! through `zwp_text_input_v3` (see `text_input`).
//!
//! One input method is connected at a time; a second gets `unavailable`.
//! It is activated while a field on the keyboard's surface is enabled and
//! told that field's surrounding text, content type and why it changed; its
//! preedit, commits and deletions go back to the field when it commits. A
//! keyboard grab gets the seat's keys while it is active, after the shell's
//! shortcuts, and the input method sends back what it does not use through
//! its virtual keyboard. Its popup surface (a candidate list) is drawn
//! under the field's cursor, flipped above when there is no room below,
//! and takes the pointer like a layer surface. Sandboxed clients do not see
//! the global, since an input method sees everything typed.

use std::{collections::HashSet, sync::Mutex};

use crate::text_input::{Edit, TextInputHandler};
use smithay::{
    backend::renderer::{
        element::{
            Kind,
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
        },
        gles::GlesRenderer,
    },
    desktop::{
        WindowSurfaceType,
        utils::{send_frames_surface_tree, under_from_surface_tree},
    },
    input::keyboard::{KeymapFile, SerializedMods},
    reexports::{
        wayland_protocols::wp::text_input::zv3::server::zwp_text_input_v3::ZwpTextInputV3,
        wayland_protocols_misc::zwp_input_method_v2::server::{
            zwp_input_method_keyboard_grab_v2::ZwpInputMethodKeyboardGrabV2,
            zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
            zwp_input_method_v2::ZwpInputMethodV2,
            zwp_input_popup_surface_v2::ZwpInputPopupSurfaceV2,
        },
        wayland_server::{
            Dispatch, DisplayHandle, GlobalDispatch, protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point, Rectangle, Scale},
};

mod field;
mod grab;
mod popup;
mod protocol;

/// A host an input method may type into.
pub trait InputMethodHandler:
    TextInputHandler
    + GlobalDispatch<ZwpInputMethodManagerV2, ()>
    + Dispatch<ZwpInputMethodManagerV2, ()>
    + Dispatch<ZwpInputMethodV2, Mutex<Edit>>
    + Dispatch<ZwpInputMethodKeyboardGrabV2, ()>
    + Dispatch<ZwpInputPopupSurfaceV2, ()>
{
    /// The input method, if one is connected.
    fn input_method(&mut self) -> &mut InputMethod;

    /// The origin of a toplevel or layer surface, wherever it is shown.
    fn surface_origin(&self, surface: &WlSurface) -> Option<Point<i32, Logical>>;

    /// The seat's modifiers.
    fn modifiers(&self) -> Option<SerializedMods>;

    /// The seat's keymap.
    fn keymap(&mut self) -> Option<KeymapFile>;
}

/// The connected input method and its popups.
#[derive(Default)]
pub struct InputMethod {
    im: Option<Connected>,
    /// Keys pressed into the grab, whose releases go there too even if it
    /// has gone inactive since; the client never saw their presses.
    grabbed: HashSet<u32>,
}

/// The connected input method.
struct Connected {
    object: ZwpInputMethodV2,
    /// The field it is active for.
    active: Option<ZwpTextInputV3>,
    grab: Option<ZwpInputMethodKeyboardGrabV2>,
    /// The modifiers the grab was last told.
    mods: Option<SerializedMods>,
    popups: Vec<Popup>,
}

struct Popup {
    object: ZwpInputPopupSurfaceV2,
    surface: WlSurface,
    /// Where it is drawn, while its input method is active.
    at: Option<Point<i32, Logical>>,
    /// The field's cursor relative to it, as last sent.
    sent: Option<Rectangle<i32, Logical>>,
}

impl InputMethod {
    /// Offers the global.
    #[must_use]
    pub fn new<D: InputMethodHandler>(dh: &DisplayHandle) -> Self {
        dh.create_global::<D, ZwpInputMethodManagerV2, ()>(1, ());
        Self::default()
    }

    /// Every popup surface, shown or not.
    pub fn surfaces(&self) -> impl Iterator<Item = &WlSurface> {
        self.im.iter().flat_map(|im| &im.popups).map(|p| &p.surface)
    }

    /// The popup surfaces being shown.
    pub fn shown_surfaces(&self) -> impl Iterator<Item = &WlSurface> {
        self.shown().map(|(surface, _)| surface)
    }

    /// The popups being shown, with where.
    fn shown(&self) -> impl Iterator<Item = (&WlSurface, Point<i32, Logical>)> {
        self.im
            .iter()
            .filter(|im| im.active.is_some())
            .flat_map(|im| &im.popups)
            .filter_map(|p| Some((&p.surface, p.at?)))
    }

    /// The popup surface under `pointer`, with where it is.
    #[must_use]
    pub fn surface_under(
        &self,
        pointer: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.shown().find_map(|(surface, at)| {
            under_from_surface_tree(surface, pointer, at, WindowSurfaceType::ALL)
                .map(|(surface, at)| (surface, at.to_f64()))
        })
    }

    /// What to draw of the popups being shown.
    pub fn elements(
        &self,
        renderer: &mut GlesRenderer,
        scale: Scale<f64>,
    ) -> Vec<WaylandSurfaceRenderElement<GlesRenderer>> {
        self.shown()
            .flat_map(|(surface, at)| {
                render_elements_from_surface_tree(
                    renderer,
                    surface,
                    at.to_physical_precise_round(scale),
                    scale,
                    1.0,
                    Kind::Unspecified,
                )
            })
            .collect()
    }

    /// Tells the popups being shown that a frame went out.
    pub fn send_frames(&self, output: &smithay::output::Output, now: std::time::Duration) {
        for (surface, _) in self.shown() {
            send_frames_surface_tree(
                surface,
                output,
                now,
                Some(std::time::Duration::ZERO),
                |_, _| Some(output.clone()),
            );
        }
    }
}
