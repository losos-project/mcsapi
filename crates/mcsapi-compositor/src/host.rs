//! The compositor state, Wayland protocol handlers, input routing and
//! rendering.

use std::{collections::HashMap, ffi::OsString, process::Child, time::Instant};

use mcsapi::WindowId;
use mcsapi_canvas::{Canvas, Event as Happened};
use smithay::{
    desktop::{PopupManager, Space, Window},
    input::Seat,
    output::Output,
    reexports::{
        calloop::{LoopHandle, LoopSignal},
        wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point},
};

#[cfg(feature = "kms")]
use smithay::wayland::{
    dmabuf::{DmabufGlobal, DmabufState},
    drm_syncobj::DrmSyncobjState,
};

use self::{backend::Backend, panels::Layer, pointer::Route};
use crate::frames::FrameStats;
use mcsapi_protocols::{
    capture::Captures, foreign::Foreign, global_menu::GlobalMenus, input_method::InputMethod,
    output_config::OutputConfig, text_input::TextInputs, workspaces::Workspaces,
};
use mcsapi_shell::Shell;

mod access;
mod automation;
mod backend;
#[cfg(feature = "kms")]
mod bare_seat;
mod blurs;
mod bounds;
mod bus_menu;
mod button;
mod capture;
mod client;
mod clipboard;
mod commands;
mod compositor;
mod cursor;
mod displays;
#[cfg(feature = "kms")]
mod dmabuf;
mod elements;
mod enhanced_assistance;
mod events;
mod foreign;
mod frame_timer;
mod fullscreen;
mod gestures;
mod global_menu;
mod globals;
#[cfg(feature = "gpui")]
mod gpui;
mod graphics;
mod held;
mod hints;
mod inject;
mod input;
mod keyboard;
mod keymap;
mod keys;
mod last_frame;
mod launch;
mod layer_shell;
mod lock;
mod output;
mod output_config;
mod painted;
mod panels;
mod pointer;
mod popups;
mod prepare;
mod present;
mod protocols;
mod readback;
mod render;
mod repaint;
mod responding;
mod routing;
mod run;
mod runtime_process;
mod scene;
mod seat;
mod security;
mod shortcuts;
mod sources;
mod stage;
mod start;
mod sync;
#[cfg(test)]
mod testing;
mod text;
mod timing;
mod toplevel;
mod waiting;
mod windows;
mod workspaces;
mod xdg_shell;

pub(crate) use run::run;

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

    globals: globals::Globals<S>,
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
    /// For the sources that wake a commit waiting on its buffer's fences, and
    /// what is done once the current event is.
    loop_handle: LoopHandle<'static, Self>,
    _hints: hints::Hints,
    toplevels: toplevel::Toplevels,
    inputs: input::Inputs<S>,
    cursors: cursor::Cursors,
    layer_shell: layer_shell::LayerShell,
    lock: lock::Lock,
    foreign: Foreign,
    global_menus: GlobalMenus,
    screen_capture: Captures,
    workspaces: Workspaces,
    automation: automation::Automation,
    input_method: InputMethod,
    timing: timing::Timing,
    output_config: OutputConfig,
    security: security::Security<S>,
    responding: responding::Responding,
    text_inputs: TextInputs,
    popups: PopupManager,
    seat: Seat<Self>,
    /// What the seat's keyboard types with.
    keymap: keymap::Keymap,
    space: Space<Window>,
    output: Output,
    displays: displays::Displays,
    backend: Backend,
    last_frame: last_frame::LastFrame,
    graphics: graphics::Graphics,
    /// The GPUI app's windows, when [`Compositor::gpui`] started one.
    #[cfg(feature = "gpui")]
    gpui: Option<gpui::Layer>,
    enhanced_assistance: enhanced_assistance::Session,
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
    waiting: Vec<waiting::Waiting>,
    keyboard_focus: Option<WindowId>,

    /// What the shell shows over all windows.
    chrome: Canvas,
    /// What is under them, and the cursors.
    decorations: Canvas,
    redraw: repaint::Redraw,
    chrome_events: Vec<Happened>,
    access: access::Access,
    agent: commands::AgentWork,
    routing: routing::Routing,
    pointer: Point<f64, Logical>,

    children: Vec<Child>,

    panels: panels::Panels,
    /// The surface the keyboard was last given to.
    keyboard_surface: Option<WlSurface>,
}
