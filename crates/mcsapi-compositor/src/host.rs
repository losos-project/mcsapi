//! The compositor state, Wayland protocol handlers, input routing and
//! rendering.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    ffi::OsString,
    process::Child,
    sync::Arc,
    time::Instant,
};

use mcsapi::WindowId;
use mcsapi_canvas::{Canvas, Event as Happened, TextureChange};
use smithay::{
    backend::{
        input::TouchSlot,
        renderer::{element::Id, gles::GlesTexture},
    },
    desktop::{PopupManager, Space, Window},
    input::{Seat, SeatState},
    output::Output,
    reexports::{
        calloop::LoopSignal,
        wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Physical, Point, Rectangle},
    wayland::{
        compositor::CompositorState,
        output::OutputManagerState,
        pointer_gestures::PointerGesturesState,
        selection::{data_device::DataDeviceState, primary_selection::PrimarySelectionState},
        shell::xdg::{XdgShellState, decoration::XdgDecorationState},
        shm::ShmState,
    },
};

#[cfg(feature = "kms")]
use smithay::{
    reexports::calloop::LoopHandle,
    wayland::{
        dmabuf::{DmabufGlobal, DmabufState},
        drm_syncobj::DrmSyncobjState,
    },
};

use self::{
    backend::Backend, damage::Seen, gestures::GestureRoute, launch::RuntimeChild, panels::Layer,
    pass::Fingerprint, pictures::Pictures, pointer::Route,
};
use crate::{
    Command, Reserved, Shell, a11y, accesskit, blur,
    frames::FrameStats,
    skydive::{AgentCursorState, CaptureRequest, HitRegions, KillSwitch},
    text_input::TextInputs,
};

mod access;
mod automation;
mod backend;
#[cfg(feature = "kms")]
mod bare_seat;
mod blurs;
mod bounds;
mod button;
mod capture;
mod client;
mod clipboard;
mod commands;
mod compositor;
pub(crate) mod cursor;
mod damage;
#[cfg(feature = "kms")]
mod dmabuf;
mod effects;
mod elements;
mod events;
mod foreign;
mod frame_timer;
mod gestures;
#[cfg(feature = "gpui")]
mod gpui;
#[cfg(feature = "kms")]
pub(crate) mod held;
mod hints;
mod inject;
mod input;
mod input_method;
mod keyboard;
mod keys;
mod launch;
mod layer_shell;
mod lock;
mod output;
mod output_config;
mod paint;
mod painted;
mod panels;
mod pass;
mod pictures;
mod pointer;
mod popups;
mod prepare;
mod present;
mod readback;
mod render;
mod repaint;
mod responding;
mod run;
mod scene;
mod seat;
mod security;
mod shortcuts;
mod skydive;
mod sources;
mod stage;
mod start;
mod surfaces;
mod sync;
#[cfg(test)]
mod testing;
mod text;
mod textures;
mod timing;
mod toplevel;
mod windows;
mod workspaces;
mod xdg_shell;

pub(crate) use run::run;
#[cfg(feature = "kms")]
pub(crate) use surfaces::draw_cursor;
#[cfg(feature = "kms")]
pub(crate) use timing::refresh;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;
const BTN_MIDDLE: u32 = 0x112;

/// Compositor state, generic over the desktop shell.
pub(crate) struct Host<S: Shell> {
    start: Instant,
    display: DisplayHandle,
    signal: LoopSignal,
    socket_name: OsString,

    compositor_state: CompositorState,
    xdg_shell_state: XdgShellState,
    _xdg_decoration_state: XdgDecorationState,
    shm_state: ShmState,
    _output_manager_state: OutputManagerState,
    _pointer_gestures_state: PointerGesturesState,
    seat_state: SeatState<Self>,
    data_device_state: DataDeviceState,
    /// The one clipboard every window shares (see `clipboard`).
    clipboard: clipboard::Clipboard<S>,
    /// `zwp_linux_dmabuf_v1`, whose global exists only on the bare seat.
    #[cfg(feature = "kms")]
    dmabuf_state: DmabufState,
    #[cfg(feature = "kms")]
    dmabuf_global: Option<DmabufGlobal>,
    /// `wp_linux_drm_syncobj_v1`, where the device supports it (see
    /// `Kms::syncobj_device`).
    #[cfg(feature = "kms")]
    syncobj_state: Option<DrmSyncobjState>,
    /// For the sources that wake a commit waiting on its buffer's fences.
    #[cfg(feature = "kms")]
    loop_handle: LoopHandle<'static, Self>,
    /// `zwp_primary_selection_device_manager_v1`: middle-click paste.
    primary_selection_state: PrimarySelectionState,
    _hints: hints::Hints,
    toplevels: toplevel::Toplevels,
    inputs: input::Inputs<S>,
    cursors: cursor::Cursors,
    layer_shell: layer_shell::LayerShell,
    lock: lock::Lock,
    foreign: foreign::Foreign,
    screen_capture: capture::Captures,
    workspaces: workspaces::Workspaces,
    automation: automation::Automation,
    input_method: input_method::InputMethod,
    timing: timing::Timing,
    output_config: output_config::OutputConfig,
    security: security::Security<S>,
    responding: responding::Responding,
    text_inputs: TextInputs,
    popups: PopupManager,
    seat: Seat<Self>,
    space: Space<Window>,
    output: Output,
    backend: Backend,
    /// The offscreen frame, when [`Backend::offscreen`].
    scene: Option<GlesTexture>,
    /// What `scene` was drawn from, while it holds everything but the
    /// cursor (see [`Fingerprint`]). A frame built from the same placements
    /// and from passes that differ only in some meshes, with no client or
    /// shell change since, draws only where they differ and copies only
    /// that to the screen, with the cursor where it is now: moving the
    /// pointer over a client costs the copy of two cursor-sized areas, and a
    /// highlight or a typed letter the box around it.
    fingerprint: Option<Fingerprint>,
    /// Where the cursor was drawn over the scene on the last frame copied
    /// to the screen, and what it showed ([`cursor::Drawn::id`]).
    shown_cursor: Option<(Rectangle<i32, Physical>, u64)>,
    /// The areas each of the last frames copied to the screen changed,
    /// newest first. A screen buffer last drawn `n` frames ago is brought up
    /// to date by copying the areas of the `n - 1` frames since and of this
    /// one, which after a cursor-only frame is a few cursor-sized squares.
    presented: VecDeque<Vec<Rectangle<i32, Physical>>>,
    gl: Option<Arc<glow::Context>>,
    blurrer: Option<blur::Blurrer>,
    /// Set once creating the blurrer failed, so it isn't retried every frame.
    blur_unavailable: bool,
    /// Where the windows are copied for [`Shell::window_pictures`].
    pictures: Option<Pictures>,
    /// The GPUI app's windows, when [`Compositor::gpui`] started one.
    #[cfg(feature = "gpui")]
    gpui: Option<gpui::Layer>,
    /// The topmost click-through Skydive overlay GPUI app, when started.
    #[cfg(feature = "gpui")]
    skydive_gpui: Option<gpui::Layer>,
    /// Whether Skydive overlay and agent cursor mode is active.
    skydive_active: bool,
    /// Interactive hit-test rectangles for the Skydive overlay.
    skydive_hit_regions: HitRegions,
    /// What the person's pointer and keyboard do in the Skydive overlay.
    skydive_pill: skydive::Pill,
    /// Whether the person or the agent has the pointer and the keyboard.
    skydive_takeover: skydive::Takeover,
    /// Secondary visible cursor driven by synthetic input.
    agent_cursor: AgentCursorState,
    /// Physical-only double-Escape and toggle hotkey detector.
    kill_switch: KillSwitch,
    /// Whether the shell asked for them this frame.
    wants_pictures: bool,
    vrr: bool,
    /// Refresh rate of the monitor showing the session window.
    refresh_mhz: u32,
    timing_checked: Option<Instant>,
    /// Frame times for the log, while it wants them.
    frames: FrameStats,

    shell: S,
    windows: HashMap<WindowId, Window>,
    /// Toplevels that have not committed yet.
    unmanaged: Vec<Window>,
    keyboard_focus: Option<WindowId>,

    /// What the shell shows over all windows.
    chrome: Canvas,
    /// What is under them, and the cursors.
    decorations: Canvas,
    /// Draws both, once GL is available.
    painter: Option<paint::Painter>,
    /// What to do with pictures before the next frame is drawn.
    textures: Vec<TextureChange>,
    /// Where both canvases ask for a frame.
    repaint: repaint::Repaint,
    /// Something on screen may have changed since the last frame: input
    /// arrived, a client sent a request, a job or command ran. A tick draws
    /// only when this holds, a canvas asked for a frame, or the shell needs one
    /// ([`Shell::needs_frame`]).
    dirty: bool,
    /// The pointer moved since the last frame. Unlike [`Host::dirty`] it
    /// does not by itself redraw the scene: the frame is built, and drawn
    /// only if the chrome shows something different for the move, such as
    /// a highlight under the pointer.
    moved: bool,
    /// A client sent a request since the last frame, such as a commit.
    /// Like `moved` it builds a frame without redrawing all of the scene:
    /// the surfaces are redrawn where their damage says, with whatever is
    /// above and below them there.
    requested: bool,
    /// Each surface as the scene last drew it, to tell what changed since.
    seen: HashMap<Id, Seen>,
    chrome_events: Vec<Happened>,
    /// The chrome's accessibility tree from its last frame.
    chrome_access: Option<accesskit::TreeUpdate>,
    merger: a11y::Merger,
    #[cfg(feature = "atspi")]
    atspi: Option<crate::atspi::Bridge>,
    /// Pending frame capture requests waiting for the next frame.
    captures: Vec<CaptureRequest>,
    /// Agent commands, carried out one per frame: a tree or capture taken right after input should show
    /// its result.
    agent_queue: VecDeque<Command>,
    /// Frames to wait after injected input before reading the tree or the
    /// screen: one for the app to handle it, one to draw the result.
    settle: u8,
    /// Whether the latest input was injected; see [`Shell::input_source`].
    synthetic: bool,
    pointer: Point<f64, Logical>,
    /// Last physical pointer position from the seat, kept independent of
    /// synthetic agent pointer moves.
    human_pointer: Point<f64, Logical>,
    route: Option<Route>,
    buttons: u32,
    /// A content press was cut off by [`Host::cancel_pointer_route`]; its
    /// releases still go to Smithay so its pressed-button state clears.
    cancelled_press: bool,
    gesture: Option<GestureRoute>,
    /// The touch point driving the pointer, from its down to its up.
    touch: Option<TouchSlot>,
    /// Keys whose press the shell consumed; their release is consumed too.
    consumed_keys: HashSet<u32>,

    children: Vec<Child>,

    /// Runtime clients this compositor started.
    runtime: Vec<RuntimeChild>,
    /// Their mapped panels and overlays, bottom to top.
    layers: Vec<Layer>,
    /// The panel a click gave the keyboard to ([`Role::Panel`] `keyboard`).
    layer_focus: Option<WlSurface>,
    /// The surface the keyboard was last given to.
    keyboard_surface: Option<WlSurface>,
    /// What the shell was last told panels cover.
    reserved: Reserved,
}
