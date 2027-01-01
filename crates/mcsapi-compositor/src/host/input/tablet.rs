//! `zwp_tablet_manager_v2`: pens on the bare seat.

use smithay::{
    backend::input::{
        AbsolutePositionEvent, ButtonState, Device, DeviceCapability, Event, InputBackend,
        ProximityState, TabletToolButtonEvent, TabletToolEvent, TabletToolProximityEvent,
        TabletToolTipEvent, TabletToolTipState,
    },
    delegate_tablet_manager,
    utils::SERIAL_COUNTER,
    wayland::tablet_manager::{TabletDescriptor, TabletSeatTrait},
};

use super::super::{BTN_LEFT, BTN_MIDDLE, BTN_RIGHT, Host};
use mcsapi_shell::Shell;

/// The tablet events [`Host::tablet_event`] takes, from any input backend.
pub(in crate::host) enum TabletInput<B: InputBackend> {
    Added(B::Device),
    Removed(B::Device),
    Axis(B::TabletToolAxisEvent),
    Proximity(B::TabletToolProximityEvent),
    Tip(B::TabletToolTipEvent),
    Button(B::TabletToolButtonEvent),
}

impl<S: Shell + 'static> Host<S> {
    /// A pen on the bare seat.
    pub(in crate::host) fn tablet_event<B: InputBackend>(&mut self, event: TabletInput<B>) {
        let area = self.displays.touch();
        let tablet_seat = self.seat.tablet_seat();
        let dh = self.display.clone();
        match event {
            TabletInput::Added(device) => {
                if device.has_capability(DeviceCapability::TabletTool) {
                    tablet_seat.add_tablet::<Self>(&dh, &TabletDescriptor::from(&device));
                }
            }
            TabletInput::Removed(device) => {
                if device.has_capability(DeviceCapability::TabletTool) {
                    tablet_seat.remove_tablet(&TabletDescriptor::from(&device));
                    if tablet_seat.count_tablets() == 0 {
                        tablet_seat.clear_tools();
                    }
                }
            }
            TabletInput::Axis(event) => {
                self.pointer = event.position_transformed(area.size) + area.loc.to_f64();
                self.pen_moved(&event, event.time_msec());
            }
            TabletInput::Proximity(event) => {
                self.pointer = event.position_transformed(area.size) + area.loc.to_f64();
                let tool = tablet_seat.add_tool::<Self>(self, &dh, &event.tool());
                let tablet = tablet_seat.get_tablet(&TabletDescriptor::from(&event.device()));
                match (event.state(), self.surface_under(), tablet) {
                    (ProximityState::In, Some(focus), Some(tablet))
                        if self.pen_targets_client() =>
                    {
                        self.inputs.pen_on_client = true;
                        tool.proximity_in(
                            self.pointer,
                            focus,
                            &tablet,
                            SERIAL_COUNTER.next_serial(),
                            event.time_msec(),
                        );
                    }
                    (ProximityState::Out, ..) => {
                        if self.inputs.pen_on_client {
                            tool.proximity_out(event.time_msec());
                        }
                        self.inputs.pen_on_client = false;
                    }
                    _ => self.pointer_motion(event.time_msec()),
                }
            }
            TabletInput::Tip(event) => {
                let pressed = event.tip_state() == TabletToolTipState::Down;
                let time = event.time_msec();
                if self.inputs.pen_on_client {
                    if let Some(tool) = tablet_seat.get_tool(&event.tool()) {
                        if pressed {
                            tool.tip_down(SERIAL_COUNTER.next_serial(), time);
                        } else {
                            tool.tip_up(time);
                        }
                    }
                    // Clicking into a window with a pen focuses it, as a
                    // click does.
                    if pressed && let Some(window) = self.content_under() {
                        self.shell.focus(window);
                    }
                } else {
                    let state = if pressed {
                        ButtonState::Pressed
                    } else {
                        ButtonState::Released
                    };
                    self.pointer_button(BTN_LEFT, state, time);
                }
            }
            TabletInput::Button(event) => {
                let time = event.time_msec();
                if self.inputs.pen_on_client {
                    if let Some(tool) = tablet_seat.get_tool(&event.tool()) {
                        tool.button(
                            event.button(),
                            event.button_state(),
                            SERIAL_COUNTER.next_serial(),
                            time,
                        );
                    }
                } else {
                    // The pen's lower and upper buttons click as right and
                    // middle (BTN_STYLUS, BTN_STYLUS2).
                    let button = match event.button() {
                        0x14b => BTN_RIGHT,
                        0x14c => BTN_MIDDLE,
                        other => other,
                    };
                    self.pointer_button(button, event.button_state(), time);
                }
            }
        }
    }

    /// Whether a pen at the pointer is over a client surface rather than
    /// the chrome or a shell press in progress.
    fn pen_targets_client(&self) -> bool {
        self.routing.route.is_none()
            && (self.pointer_on_layer()
                || (!self.chrome_wants_pointer() && self.content_under().is_some()))
    }

    fn pen_moved<B: InputBackend>(&mut self, event: &impl TabletToolEvent<B>, time: u32) {
        let tablet_seat = self.seat.tablet_seat();
        let tool = tablet_seat.get_tool(&event.tool());
        let tablet = tablet_seat.get_tablet(&TabletDescriptor::from(&event.device()));
        let on_client = self.pen_targets_client() || self.inputs.pen_on_client;
        let (Some(tool), Some(tablet), true) = (tool, tablet, on_client) else {
            self.pointer_motion(time);
            return;
        };
        if event.pressure_has_changed() {
            tool.pressure(event.pressure());
        }
        if event.distance_has_changed() {
            tool.distance(event.distance());
        }
        if event.tilt_has_changed() {
            tool.tilt(event.tilt());
        }
        if event.slider_has_changed() {
            tool.slider_position(event.slider_position());
        }
        if event.rotation_has_changed() {
            tool.rotation(event.rotation());
        }
        if event.wheel_has_changed() {
            tool.wheel(event.wheel_delta(), event.wheel_delta_discrete());
        }
        let focus = self.surface_under();
        self.inputs.pen_on_client = focus.is_some();
        tool.motion(
            self.pointer,
            focus,
            &tablet,
            SERIAL_COUNTER.next_serial(),
            time,
        );
    }
}

delegate_tablet_manager!(@<S: Shell + 'static> Host<S>);
