//! The protocol's objects, and the state a client commits through them.

use smithay::{
    reexports::{
        wayland_protocols::wp::text_input::zv3::server::{
            zwp_text_input_manager_v3::{self, ZwpTextInputManagerV3},
            zwp_text_input_v3::{self, ChangeCause, ContentHint, ContentPurpose, ZwpTextInputV3},
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
            backend::ClientId,
        },
    },
    utils::Rectangle,
};

use super::{Field, Instance, Pending};
use crate::{Shell, host::Host};

impl<S: Shell + 'static> GlobalDispatch<ZwpTextInputManagerV3, ()> for Host<S> {
    fn bind(
        _state: &mut Self,
        _handle: &DisplayHandle,
        _client: &Client,
        resource: New<ZwpTextInputManagerV3>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }
}

impl<S: Shell + 'static> Dispatch<ZwpTextInputManagerV3, ()> for Host<S> {
    fn request(
        state: &mut Self,
        _client: &Client,
        _resource: &ZwpTextInputManagerV3,
        request: zwp_text_input_manager_v3::Request,
        _data: &(),
        _dhandle: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        // There is one seat, so the seat argument needs no lookup.
        if let zwp_text_input_manager_v3::Request::GetTextInput { id, .. } = request {
            let object = data_init.init(id, ());
            let inputs = state.text_inputs_mut();
            let entered = inputs
                .focus
                .clone()
                .filter(|s| s.client().map(|c| c.id()) == object.client().map(|c| c.id()));
            if let Some(surface) = &entered {
                object.enter(surface);
            }
            inputs.instances.push(Instance {
                object,
                entered,
                pending: Pending::default(),
                enabled: false,
                password: false,
                field: Field::default(),
                serial: 0,
            });
        }
    }
}

impl<S: Shell + 'static> Dispatch<ZwpTextInputV3, ()> for Host<S> {
    fn request(
        state: &mut Self,
        _client: &Client,
        resource: &ZwpTextInputV3,
        request: zwp_text_input_v3::Request,
        _data: &(),
        _dhandle: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        let inputs = state.text_inputs_mut();
        let mut committed = false;
        if let zwp_text_input_v3::Request::Destroy = request {
            inputs.instances.retain(|i| i.object != *resource);
        } else if let Some(instance) = inputs.instances.iter_mut().find(|i| i.object == *resource) {
            match request {
                zwp_text_input_v3::Request::Enable => instance.pending.enable = Some(true),
                zwp_text_input_v3::Request::Disable => instance.pending.enable = Some(false),
                zwp_text_input_v3::Request::SetContentType { hint, purpose } => {
                    // A keyboard that learns words must not learn passwords
                    // or PINs.
                    instance.pending.password = Some(matches!(
                        purpose.into_result(),
                        Ok(ContentPurpose::Password | ContentPurpose::Pin)
                    ));
                    instance.pending.content = Some((
                        hint.into_result().unwrap_or(ContentHint::None),
                        purpose.into_result().unwrap_or(ContentPurpose::Normal),
                    ));
                }
                zwp_text_input_v3::Request::SetSurroundingText {
                    text,
                    cursor,
                    anchor,
                } => {
                    instance.pending.surrounding = Some((
                        text,
                        u32::try_from(cursor).unwrap_or(0),
                        u32::try_from(anchor).unwrap_or(0),
                    ));
                }
                zwp_text_input_v3::Request::SetTextChangeCause { cause } => {
                    instance.pending.cause = cause.into_result().ok();
                }
                zwp_text_input_v3::Request::SetCursorRectangle {
                    x,
                    y,
                    width,
                    height,
                } => {
                    instance.pending.cursor =
                        Some(Rectangle::new((x, y).into(), (width, height).into()));
                }
                zwp_text_input_v3::Request::Commit => {
                    instance.serial = instance.serial.wrapping_add(1);
                    let pending = std::mem::take(&mut instance.pending);
                    if let Some(enable) = pending.enable {
                        // Enabling resets the content type, surrounding
                        // text and cursor, unless the same commit sets them
                        // again.
                        instance.enabled = enable && instance.entered.is_some();
                        instance.password = false;
                        instance.field = Field::default();
                    }
                    if let Some(password) = pending.password {
                        instance.password = password;
                    }
                    let field = &mut instance.field;
                    if let Some(surrounding) = pending.surrounding {
                        field.surrounding = Some(surrounding);
                    }
                    // The cause is per commit: anything but the input
                    // method's own edit says so every time.
                    field.cause = pending.cause.unwrap_or(ChangeCause::InputMethod);
                    if let Some((hint, purpose)) = pending.content {
                        field.hint = hint;
                        field.purpose = purpose;
                    }
                    if let Some(cursor) = pending.cursor {
                        field.cursor = Some(cursor);
                    }
                    committed = true;
                }
                _ => {}
            }
        }
        inputs.dirty |= committed;
        state.text_input_changed();
    }

    fn destroyed(state: &mut Self, _client: ClientId, resource: &ZwpTextInputV3, _data: &()) {
        state
            .text_inputs_mut()
            .instances
            .retain(|i| i.object != *resource);
        state.text_input_changed();
    }
}
