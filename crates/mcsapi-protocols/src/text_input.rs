//! `zwp_text_input_v3`: lets the shell's own on-screen keyboard know when a
//! client's text field has focus, and type into it as committed text.
//!
//! Smithay ships this protocol too, but its implementation only forwards to
//! an `input_method_v2` client and drops every request while none is
//! connected. The shell draws its keyboard itself rather than running one as
//! a separate client, so this is a small implementation of the client-facing
//! half on its own: enter and leave follow keyboard focus, an enabled field
//! is reported through [`Shell::text_input`](mcsapi_shell::Shell::text_input), and text typed on the
//! on-screen keyboard reaches it with `commit_string`.
//!
//! GTK 3 and 4 and Qt 6 all enable text-input-v3 on the focused field when
//! the compositor offers it.
//!
//! The field's surrounding text, content type and cursor rectangle are kept
//! for an input method client (fcitx5, squeekboard) connected through
//! `zwp_input_method_v2` (see [`input_method`](crate::input_method)), whose preedit, commits
//! and deletions reach the field with [`TextInputs::apply`].

use smithay::{
    reexports::{
        wayland_protocols::wp::text_input::zv3::server::{
            zwp_text_input_manager_v3::ZwpTextInputManagerV3,
            zwp_text_input_v3::{ChangeCause, ContentHint, ContentPurpose, ZwpTextInputV3},
        },
        wayland_server::{
            Dispatch, DisplayHandle, GlobalDispatch, Resource, protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Rectangle},
};

use crate::ProtocolHost;
use mcsapi_shell::TextField;

mod field;
mod protocol;

pub use field::{Edit, Field};

/// One client's text input object, with its double-buffered state.
struct Instance {
    object: ZwpTextInputV3,
    /// The surface it was sent `enter` for, while it has one.
    entered: Option<WlSurface>,
    pending: Pending,
    enabled: bool,
    password: bool,
    field: Field,
    /// Commit requests so far; `done` echoes it back.
    serial: u32,
}

#[derive(Default)]
struct Pending {
    enable: Option<bool>,
    password: Option<bool>,
    surrounding: Option<(String, u32, u32)>,
    cause: Option<ChangeCause>,
    content: Option<(ContentHint, ContentPurpose)>,
    cursor: Option<Rectangle<i32, Logical>>,
}

/// A host with text fields to type into.
pub trait TextInputHandler:
    ProtocolHost
    + GlobalDispatch<ZwpTextInputManagerV3, ()>
    + Dispatch<ZwpTextInputManagerV3, ()>
    + Dispatch<ZwpTextInputV3, ()>
{
    /// The fields.
    fn text_inputs(&mut self) -> &mut TextInputs;

    /// Called when a field was enabled, disabled or committed something.
    fn text_input_changed(&mut self);
}

/// Every text input object, and which one is enabled.
#[derive(Default)]
pub struct TextInputs {
    instances: Vec<Instance>,
    focus: Option<WlSurface>,
    /// What the shell was last told, so it hears only changes.
    reported: Option<TextField>,
    /// Whether the enabled field committed or focus moved since an input
    /// method last heard.
    dirty: bool,
}

impl TextInputs {
    /// Advertises the global.
    pub fn global<D: TextInputHandler>(display: &DisplayHandle) {
        display.create_global::<D, ZwpTextInputManagerV3, ()>(1, ());
    }

    /// Follows keyboard focus: inputs on the old surface's client leave it,
    /// and inputs on the new one's client enter it.
    pub fn set_focus(&mut self, surface: Option<WlSurface>) {
        if self.focus == surface {
            return;
        }
        for instance in &mut self.instances {
            if let Some(old) = instance.entered.take() {
                instance.object.leave(&old);
                // Leaving disables, per the protocol; the client enables
                // again after its next enter.
                instance.enabled = false;
            }
        }
        if let Some(surface) = &surface {
            let client = surface.client().map(|c| c.id());
            for instance in &mut self.instances {
                if instance.object.client().map(|c| c.id()) == client {
                    instance.object.enter(surface);
                    instance.entered = Some(surface.clone());
                }
            }
        }
        self.focus = surface;
        self.dirty = true;
    }

    /// The enabled field on the focused surface, if any.
    fn active(&self) -> Option<&Instance> {
        self.instances
            .iter()
            .find(|i| i.enabled && i.entered.is_some())
    }

    /// The enabled field on the focused surface: its object, which tells
    /// one field from another, the surface it is on and its state.
    pub fn field(&self) -> Option<(&ZwpTextInputV3, &WlSurface, &Field)> {
        let i = self.active()?;
        Some((&i.object, i.entered.as_ref()?, &i.field))
    }

    /// Whether the enabled field changed since this was last asked.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Applies an input method's edit to the enabled field. Returns
    /// `false` when there is none.
    pub fn apply(&self, edit: Edit) -> bool {
        let Some(instance) = self.active() else {
            return false;
        };
        // The protocol's order: delete, then commit, then the preedit,
        // which is cleared unless the edit sets one.
        if let Some((before, after)) = edit.delete {
            instance.object.delete_surrounding_text(before, after);
        }
        if let Some(text) = edit.commit {
            instance.object.commit_string(Some(text));
        }
        match edit.preedit {
            Some((text, begin, end)) => instance.object.preedit_string(Some(text), begin, end),
            None => instance.object.preedit_string(None, 0, 0),
        }
        instance.object.done(instance.serial);
        true
    }

    /// The field to report to the shell, if it changed since last time.
    pub fn changed(&mut self) -> Option<Option<TextField>> {
        let now = self.active().map(|i| TextField {
            password: i.password,
        });
        (now != self.reported).then(|| {
            self.reported = now;
            now
        })
    }

    /// Commits `text` to the enabled field. Returns `false` when there is
    /// none, so the caller can fall back to synthesized key presses.
    pub fn commit_string(&self, text: &str) -> bool {
        let Some(instance) = self.active() else {
            return false;
        };
        instance.object.commit_string(Some(text.to_owned()));
        instance.object.done(instance.serial);
        true
    }
}
