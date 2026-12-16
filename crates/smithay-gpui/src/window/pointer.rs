//! The pointer's state, which GPUI events carry but the compositor does not.

use std::time::{Duration, Instant};

use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent,
    NavigationDirection, Pixels, PlatformInput, Point, point, px,
};

use crate::{Button, Input, Modifier, Mods};

/// Where the pointer is, which button is down, and the clicks so far.
#[derive(Default)]
pub(crate) struct Pointer {
    position: Point<Pixels>,
    pressed: Option<MouseButton>,
    last_click: Option<Click>,
}

struct Click {
    at: Instant,
    button: MouseButton,
    position: Point<Pixels>,
    count: usize,
}

impl Click {
    /// Whether a press of `button` at `position`, `now`, extends this click.
    fn continues(&self, button: MouseButton, now: Instant, position: Point<Pixels>) -> bool {
        self.button == button
            && now.duration_since(self.at) < Duration::from_millis(400)
            && (self.position.x - position.x).abs() < px(4.0)
            && (self.position.y - position.y).abs() < px(4.0)
    }
}

impl Button {
    fn to_gpui(self) -> MouseButton {
        match self {
            Self::Left => MouseButton::Left,
            Self::Middle => MouseButton::Middle,
            Self::Right => MouseButton::Right,
            Self::Back => MouseButton::Navigate(NavigationDirection::Back),
            Self::Forward => MouseButton::Navigate(NavigationDirection::Forward),
        }
    }
}

impl Mods {
    pub(crate) fn to_gpui(self) -> Modifiers {
        Modifiers {
            control: self.holds(Modifier::Control),
            alt: self.holds(Modifier::Alt),
            shift: self.holds(Modifier::Shift),
            platform: self.holds(Modifier::Logo),
            function: false,
        }
    }
}

impl Pointer {
    pub(crate) fn position(&self) -> Point<Pixels> {
        self.position
    }

    /// Turns a pointer input into the event GPUI expects, or `None` for input
    /// that is not the pointer's.
    pub(crate) fn event(&mut self, input: &Input, modifiers: Modifiers) -> Option<PlatformInput> {
        match *input {
            Input::Motion { x, y } => {
                self.position = point(px(x), px(y));
                Some(PlatformInput::MouseMove(MouseMoveEvent {
                    position: self.position,
                    pressed_button: self.pressed,
                    modifiers,
                }))
            }
            Input::Left => Some(PlatformInput::MouseExited(MouseExitEvent {
                position: self.position,
                pressed_button: self.pressed,
                modifiers,
            })),
            Input::Button { button, pressed } => {
                Some(self.button(button.to_gpui(), pressed, modifiers))
            }
            _ => None,
        }
    }

    fn button(
        &mut self,
        button: MouseButton,
        pressed: bool,
        modifiers: Modifiers,
    ) -> PlatformInput {
        if !pressed {
            self.pressed = None;
            let click_count = self.last_click.as_ref().map_or(1, |click| click.count);
            return PlatformInput::MouseUp(MouseUpEvent {
                button,
                position: self.position,
                modifiers,
                click_count,
            });
        }
        self.pressed = Some(button);
        let click_count = self.count_click(button);
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            position: self.position,
            modifiers,
            click_count,
            first_mouse: false,
        })
    }

    /// Counts a press as the next click of a run when it follows the last one
    /// soon, on the same button, close by.
    fn count_click(&mut self, button: MouseButton) -> usize {
        let now = Instant::now();
        let count = match &self.last_click {
            Some(last) if last.continues(button, now, self.position) => last.count + 1,
            _ => 1,
        };
        self.last_click = Some(Click {
            at: now,
            button,
            position: self.position,
            count,
        });
        count
    }
}
