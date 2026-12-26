//! `xdg_toplevel_tag_manager_v1`: a window's stable tag and description.

use std::sync::{Mutex, PoisonError};

use mcsapi::WindowId;
use smithay::{
    delegate_xdg_toplevel_tag,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    wayland::{
        compositor::with_states, shell::xdg::ToplevelSurface,
        xdg_toplevel_tag::XdgToplevelTagHandler,
    },
};

use super::super::Host;
use mcsapi_shell::{Shell, WindowHint};

impl<S: Shell + 'static> Host<S> {
    /// The toplevel behind an `xdg_toplevel`, mapped or not yet.
    fn toplevel_surface(&self, toplevel: &XdgToplevel) -> Option<ToplevelSurface> {
        self.globals
            .xdg_shell
            .toplevel_surfaces()
            .iter()
            .find(|t| t.xdg_toplevel() == toplevel)
            .cloned()
    }

    fn window_of_xdg(&self, toplevel: &XdgToplevel) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|(_, w)| w.toplevel().is_some_and(|t| t.xdg_toplevel() == toplevel))
            .map(|(id, _)| *id)
    }
}

/// A toplevel's tag and description. Kept here rather than read from
/// Smithay's `XdgToplevelTagSurfaceData`, which 0.7 fills with the
/// description in place of the tag.
#[derive(Default)]
struct Tags(Mutex<(Option<String>, Option<String>)>);

pub(super) fn tag_of(surface: &WlSurface) -> (Option<String>, Option<String>) {
    with_states(surface, |states| {
        states
            .data_map
            .get::<Tags>()
            .map(|t| t.0.lock().unwrap_or_else(PoisonError::into_inner).clone())
            .unwrap_or_default()
    })
}

fn set_tags(toplevel: &ToplevelSurface, f: impl FnOnce(&mut (Option<String>, Option<String>))) {
    with_states(toplevel.wl_surface(), |states| {
        let tags = states.data_map.get_or_insert_threadsafe(Tags::default);
        f(&mut tags.0.lock().unwrap_or_else(PoisonError::into_inner));
    });
}

impl<S: Shell + 'static> XdgToplevelTagHandler for Host<S> {
    fn set_tag(&mut self, toplevel: XdgToplevel, tag: String) {
        let Some(surface) = self.toplevel_surface(&toplevel) else {
            return;
        };
        set_tags(&surface, |t| t.0 = Some(tag.clone()));
        if let Some(id) = self.window_of_xdg(&toplevel) {
            self.shell.window_hint(id, WindowHint::Tag(tag));
        }
    }

    fn set_description(&mut self, toplevel: XdgToplevel, description: String) {
        let Some(surface) = self.toplevel_surface(&toplevel) else {
            return;
        };
        set_tags(&surface, |t| t.1 = Some(description.clone()));
        if let Some(id) = self.window_of_xdg(&toplevel) {
            self.shell
                .window_hint(id, WindowHint::Description(description));
        }
    }
}

delegate_xdg_toplevel_tag!(@<S: Shell + 'static> Host<S>);
