//! Relative motion, and pointers locked in place or confined to a region.

use smithay::{
    delegate_pointer_constraints, delegate_relative_pointer,
    input::pointer::{PointerHandle, RelativeMotionEvent},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
    wayland::pointer_constraints::{
        PointerConstraint, PointerConstraintsHandler, with_pointer_constraint,
    },
};

use super::super::Host;
use mcsapi_shell::Shell;

impl<S: Shell + 'static> Host<S> {
    /// Moves the pointer by a relative motion from the seat (or the delta
    /// between two absolute positions nested), honouring a lock or
    /// confinement on the surface under it, and reports the raw motion to
    /// relative-pointer clients. Returns where the pointer goes.
    pub(in crate::host) fn relative_motion(
        &mut self,
        to: Point<f64, Logical>,
        delta: Point<f64, Logical>,
        delta_unaccel: Point<f64, Logical>,
        utime: u64,
    ) -> Point<f64, Logical> {
        let Some(pointer) = self.seat.get_pointer() else {
            return to;
        };
        let focus = self.surface_under_pointer_focus(&pointer);
        pointer.relative_motion(
            self,
            focus.clone(),
            &RelativeMotionEvent {
                delta,
                delta_unaccel,
                utime,
            },
        );
        let Some((surface, origin)) = focus else {
            return to;
        };
        let from = self.pointer;
        let shown = self.shown_part(&surface, origin);
        with_pointer_constraint(&surface, &pointer, |constraint| {
            let Some(constraint) = constraint.filter(|c| c.is_active()) else {
                return to;
            };
            match &*constraint {
                PointerConstraint::Locked(_) => from,
                // Outside the region the pointer stays where it was, as
                // weston and wlroots do; the region is usually a rectangle
                // the client draws its cursor in.
                PointerConstraint::Confined(_) => {
                    let local = (to - origin).to_i32_round();
                    let inside = shown.is_some_and(|part| part.contains(to))
                        && constraint.region().is_none_or(|r| r.contains(local));
                    if inside { to } else { from }
                }
            }
        })
    }

    /// The pointer's focus surface and its origin, if the pointer is on a
    /// client.
    pub(super) fn surface_under_pointer_focus(
        &self,
        pointer: &PointerHandle<Self>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        let focus = pointer.current_focus()?;
        self.surface_under().filter(|(s, _)| *s == focus)
    }

    /// Activates a constraint on the surface under the pointer once the
    /// pointer is inside its region.
    pub(in crate::host) fn activate_constraint(&mut self) {
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        let Some((surface, origin)) = self.surface_under_pointer_focus(&pointer) else {
            return;
        };
        let local = (self.pointer - origin).to_i32_round();
        with_pointer_constraint(&surface, &pointer, |constraint| {
            if let Some(constraint) = constraint
                && !constraint.is_active()
                && constraint.region().is_none_or(|r| r.contains(local))
            {
                constraint.activate();
            }
        });
    }
}

impl<S: Shell + 'static> PointerConstraintsHandler for Host<S> {
    fn new_constraint(&mut self, _surface: &WlSurface, _pointer: &PointerHandle<Self>) {
        self.activate_constraint();
    }

    /// Where a locked pointer should appear when the lock ends; the
    /// compositor draws its cursor at the pointer, so it moves there, or as
    /// near as the part of the surface its window shows goes.
    fn cursor_position_hint(
        &mut self,
        surface: &WlSurface,
        pointer: &PointerHandle<Self>,
        location: Point<f64, Logical>,
    ) {
        let active =
            with_pointer_constraint(surface, pointer, |c| c.is_some_and(|c| c.is_active()));
        if !active {
            return;
        }
        if let Some((_, origin)) = self.surface_under_pointer_focus(pointer)
            && let Some(part) = self.shown_part(surface, origin)
            && let Some(to) = part.nearest(origin + location)
            && self.place_pointer(surface, to)
        {
            pointer.set_location(to);
        }
    }
}

delegate_relative_pointer!(@<S: Shell + 'static> Host<S>);
delegate_pointer_constraints!(@<S: Shell + 'static> Host<S>);
