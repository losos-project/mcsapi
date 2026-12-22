//! What the compositor tells the app.

use crate::WindowId;

/// A pointer button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// The primary button.
    Left,
    /// The wheel button.
    Middle,
    /// The secondary button.
    Right,
    /// The back button of a mouse.
    Back,
    /// The forward button of a mouse.
    Forward,
}

/// A modifier key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Modifier {
    /// Control.
    Control = 1,
    /// Alt.
    Alt = 2,
    /// Shift.
    Shift = 4,
    /// The logo key, which GPUI calls the platform key.
    Logo = 8,
}

/// Which modifier keys are held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods(u8);

impl Mods {
    /// These modifiers, and `modifier` too.
    #[must_use]
    pub fn with(self, modifier: Modifier) -> Self {
        Self(self.0 | modifier as u8)
    }

    /// Whether `modifier` is held.
    #[must_use]
    pub fn holds(self, modifier: Modifier) -> bool {
        self.0 & modifier as u8 != 0
    }
}

/// One input event for a window. Positions are logical pixels from its top
/// left corner.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// The pointer moved over the window.
    Motion {
        /// Distance from the left edge.
        x: f32,
        /// Distance from the top edge.
        y: f32,
    },
    /// The pointer left the window.
    Left,
    /// A button changed, with the pointer where the last motion left it.
    Button {
        /// Which button.
        button: Button,
        /// Whether it went down.
        pressed: bool,
    },
    /// The wheel or a touchpad scrolled.
    Scroll {
        /// Horizontal travel.
        dx: f32,
        /// Vertical travel.
        dy: f32,
        /// Whether the travel counts lines, not pixels.
        lines: bool,
    },
    /// A key changed.
    Key {
        /// GPUI's name for the key: `a`, `enter`, `left`, `f5`.
        key: String,
        /// The text it types, when it types any.
        text: Option<String>,
        /// Whether it went down.
        pressed: bool,
        /// Whether this is auto-repeat.
        repeat: bool,
    },
    /// Text for the focused field that no key typed: a paste, or the
    /// on-screen keyboard.
    Text(String),
    /// The held modifiers changed.
    Modifiers(Mods),
}

/// A message from the compositor to the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// A vblank: draw every window that asked.
    Tick,
    /// Input for one window.
    Input {
        /// The window it is for.
        window: WindowId,
        /// What happened.
        input: Input,
    },
    /// The window got another size or scale.
    Resize {
        /// The window resized.
        window: WindowId,
        /// New width, in logical pixels.
        width: f32,
        /// New height, in logical pixels.
        height: f32,
        /// Device pixels per logical pixel.
        scale: f32,
    },
    /// The window gained or lost keyboard focus.
    Active {
        /// The window concerned.
        window: WindowId,
        /// Whether it has focus now.
        active: bool,
    },
    /// Close the window, if the app agrees.
    Close(WindowId),
}
