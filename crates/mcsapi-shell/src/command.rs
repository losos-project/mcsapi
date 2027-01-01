//! What the shell asks of the host.

use mcsapi::{Geometry, WindowId};

use crate::{
    DisplayLayout, Input, Keysym, RuntimeClient, StopReason, client::Sandbox, press::Modifiers,
};

/// Work for the host, returned by [`Shell::take_commands`](crate::Shell::take_commands).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Command {
    /// Launch an app: the program from [`Shell::spawn_argv`](crate::Shell::spawn_argv) with
    /// `WAYLAND_DISPLAY` pointing at this session.
    Launch(String),
    /// Show what a process has waiting ([`Shell::window_waits`](crate::Shell::window_waits)).
    ShowWaiting(u32),
    /// Ask a window to close.
    Close(WindowId),
    /// Start a runtime client (see [`RuntimeClient`]).
    Runtime(RuntimeClient),
    /// End the session.
    Quit,
    /// Build the accessibility tree and pass it to [`Shell::described`](crate::Shell::described)
    /// with this request number.
    Describe(u64),
    /// Read back the next frame and pass it to [`Shell::captured`](crate::Shell::captured) with
    /// this request number.
    Capture(u64),
    /// Read back the next frame with explicit overlay-exclusion control and
    /// pass it to [`Shell::captured`](crate::Shell::captured) with `id`.
    CaptureWith {
        /// Request identifier passed back to [`Shell::captured`](crate::Shell::captured).
        id: u64,
        /// When `true`, capture the underlying desktop and applications before
        /// compositing the Enhanced Assistance overlay and agent cursor.
        exclude_overlay: bool,
    },
    /// Activate the topmost Enhanced Assistance overlay and secondary agent cursor.
    StartEnhancedAssistance,
    /// Stop an active Enhanced Assistance session, drop pending synthetic input, clear
    /// overlay hit regions, and notify
    /// [`Shell::enhanced_assistance_stopped`](crate::Shell::enhanced_assistance_stopped).
    StopEnhancedAssistance(StopReason),
    /// Open and stop Enhanced Assistance with this shortcut from now on, or with none.
    SetEnhancedAssistanceHotkey(Option<(Keysym, Modifiers)>),
    /// Update the interactive hit-test rectangles for the Enhanced Assistance overlay.
    /// Pointer events inside these rectangles route to the overlay; all other
    /// pointer events pass through to underlying windows and chrome.
    SetEnhancedAssistanceHitRegions(Vec<Geometry>),
    /// Update the secondary visible agent cursor independently of the user's
    /// physical pointer.
    SetAgentCursor {
        /// Whether the agent cursor is active and rendered.
        active: bool,
        /// Logical X coordinate.
        x: i32,
        /// Logical Y coordinate.
        y: i32,
        /// Whether a synthetic click indicator is shown.
        clicking: bool,
        /// Optional short label drawn beside the agent cursor.
        label: Option<String>,
    },
    /// Perform an accessibility action on an element of the tree, as a
    /// screen reader would. Counts as synthetic input
    /// ([`Shell::input_source`](crate::Shell::input_source)). Act and [`Command::Input`] run one
    /// per frame in the order sent, so each click is seen on the frame the
    /// last one produced.
    Act {
        /// [`a11y::Element::id`](mcsapi_a11y::Element::id).
        element: u64,
        /// The action; [`accesskit::Action::SetValue`] focuses the element
        /// and replaces its text with `value`.
        action: accesskit::Action,
        /// Text for [`accesskit::Action::SetValue`].
        value: Option<String>,
    },
    /// Inject input as if it came from the seat (see [`Input`]). Paced
    /// like [`Command::Act`], and synthetic as well.
    Input(Input),
    /// Switch the keyboard layout, for every client and the chrome alike,
    /// for example when a setup screen offers the layouts to try. Fields are
    /// XKB names as in `localectl list-x11-keymap-layouts`; empty ones fall
    /// back to xkbcommon's defaults (`XKB_DEFAULT_*`, then `us`).
    Keymap {
        /// Layouts, comma-separated (`us`, `de,ru`).
        layout: String,
        /// Variants, one per layout (`nodeadkeys`), or empty.
        variant: String,
        /// Options (`grp:alt_shift_toggle`), or empty for none with the
        /// layouts named.
        options: String,
    },
    /// Arrange the displays from now on, those plugged in later too.
    /// [`Shell::set_displays`](crate::Shell::set_displays) says what came of it.
    Displays(DisplayLayout),
    /// Listen on a Unix socket at `socket` for the clients of one sandbox,
    /// as if a sandbox engine had opened it with `wp_security_context_v1`:
    /// every client that connects there is marked with `sandbox`, kept from
    /// the privileged globals, and reported through
    /// [`Shell::window_sandbox`](crate::Shell::window_sandbox). For a sandbox the shell runs
    /// itself (a virtual machine's windows, say), which has no Wayland connection to
    /// ask for one with. Whatever is at `socket` already is replaced; the
    /// directory should be one only the session's user can enter.
    Sandbox {
        /// Where to listen.
        socket: std::path::PathBuf,
        /// What to mark its clients with.
        sandbox: Sandbox,
    },
    /// Stop listening at a socket [`Command::Sandbox`] opened, and remove
    /// it. Clients already connected through it stay connected.
    CloseSandbox(std::path::PathBuf),
    /// Tell a window's app that the person picked an item of the menus it
    /// sent ([`WindowHint::Menus`](crate::WindowHint::Menus)).
    PickMenuItem {
        /// The window the menus were shown for.
        window: WindowId,
        /// The item's ID.
        item: String,
    },
}

/// A frame read back with [`Command::Capture`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Capture {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Rows top to bottom, 4 bytes (RGBA) per pixel.
    pub rgba: Vec<u8>,
}
