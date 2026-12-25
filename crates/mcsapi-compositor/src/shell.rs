//! The desktop shell a session is run with.

use std::time::Duration;

use mcsapi::WindowId;
use mcsapi_canvas::{Canvas, Painter, Pos2, Rect};

use crate::{
    Blur, GestureEvent, OutputTiming, Reserved, StopReason, WindowPictures, a11y, accesskit,
    client::{ClientRequest, Sandbox, TextField, WindowHint},
    command::{Capture, Command},
    placement::Placement,
    press::{KeyInput, KeyRoute, Press},
    workspace::WorkspaceInfo,
};

#[cfg(feature = "gpui")]
use crate::GpuiPictures;

/// The desktop shell driven by the compositor.
///
/// Coordinates are logical and output-relative. Only window bookkeeping and
/// [`Shell::placements`] are required; everything else has a neutral default.
pub trait Shell: 'static {
    /// Starts managing a new window (on its first commit, when its app ID and
    /// title are known) and returns its ID.
    fn map_window(&mut self, app_id: &str, title: &str) -> WindowId;

    /// Stops managing a destroyed window.
    fn unmap_window(&mut self, window: WindowId);

    /// The output was resized.
    fn set_output(&mut self, size: (i32, i32));

    /// Runtime panels ([`Role::Panel`](crate::Role::Panel)) now cover these strips along the
    /// output's edges; keep windows out of them.
    fn set_reserved(&mut self, _reserved: Reserved) {}

    /// The keyboard-focused window.
    fn focused(&self) -> Option<WindowId>;

    /// Visible windows, bottom to top.
    fn placements(&self) -> Vec<Placement>;

    /// A window changed its title.
    fn set_title(&mut self, _window: WindowId, _title: &str) {}

    /// A window changed its app ID. GPUI and some other toolkits set it
    /// only after the commit that maps the window, so
    /// [`Shell::map_window`] can see `app`.
    fn set_app_id(&mut self, _window: WindowId, _app_id: &str) {}

    /// The window that was just mapped belongs to a client that connected
    /// through a sandbox's socket. Called right after [`Shell::map_window`],
    /// before the window is first placed, and only for such clients: a window
    /// that never gets this call came from outside any sandbox.
    fn window_sandbox(&mut self, _window: WindowId, _sandbox: &Sandbox) {}

    /// The process that made the window that was just mapped, from its
    /// Wayland connection's peer credentials. Called right after
    /// [`Shell::map_window`] (and [`Shell::window_sandbox`]). For a client
    /// behind a proxy, such as waypipe or a sandbox's, it is the proxy.
    fn window_process(&mut self, _window: WindowId, _pid: u32) {}

    /// A window stopped answering the compositor's pings (`responding` is
    /// false), or answered again. It is pinged when it is clicked or typed
    /// into, and is told about once its client has gone five seconds
    /// without a pong: it is stuck outside its event loop, and drawing it
    /// again will not happen until it gets back. Every window of the same
    /// client changes together.
    fn window_responding(&mut self, _window: WindowId, _responding: bool) {}

    /// Focus a window (secondary clicks on window content).
    fn focus(&mut self, _window: WindowId) {}

    /// The Wayland socket is ready; clients connect with this
    /// `WAYLAND_DISPLAY`.
    fn session_started(&mut self, _wayland_display: &str) {}

    /// Called about every frame for clocks and other polled state.
    fn tick(&mut self) {}

    /// Whether something the shell paints changed in a way the host cannot
    /// see, asked every tick right after [`Shell::tick`]: a clock's minute
    /// turned, a background thread answered, a window is sliding. The host
    /// draws a frame only when this holds, or input, a client, a
    /// [`Command`] or a job changed something, or one of its canvases
    /// asked to be drawn again ([`Canvas::request_repaint`] and
    /// [`Canvas::request_repaint_after`], as an animation or an app waiting on a
    /// thread does). Otherwise the screen keeps the last frame and nothing
    /// is drawn: drawing every tick cost a whole frame of GPU (or, on a
    /// software renderer, CPU) work sixty times a second while nothing on
    /// screen moved.
    ///
    /// The default draws every tick, for shells that keep state of their
    /// own that their chrome shows.
    fn needs_frame(&mut self) -> bool {
        true
    }

    /// Whether the chrome owns the pointer at `at` (bars, overlays).
    fn chrome_wants_pointer(&self, _at: (i32, i32)) -> bool {
        false
    }

    /// A primary-button press outside the chrome.
    fn pointer_down(&mut self, _at: (i32, i32), _time_ms: u64) -> Press {
        Press::Client
    }

    /// Pointer motion during a press the shell handled.
    fn pointer_motion(&mut self, _at: (i32, i32)) {}

    /// Release of a press the shell handled.
    fn pointer_up(&mut self) {}

    /// Decides who gets a key. Called for every press and release. Releases
    /// of consumed presses are still offered here, but remain hidden from clients.
    fn key(&mut self, _key: &KeyInput) -> KeyRoute {
        KeyRoute::Client
    }

    /// A touchpad gesture. Return `true` from a begin event to take the whole
    /// gesture (for example three-finger swipes between workspaces); its later
    /// events then all come here and the return value is ignored. Gestures
    /// the shell leaves go to the chrome or the content under the pointer.
    fn gesture(&mut self, _event: &GestureEvent) -> bool {
        false
    }

    /// A client asked to change its window state.
    fn client_request(&mut self, _window: WindowId, _request: ClientRequest) {}

    /// Paints the desktop background.
    fn paint_background(&mut self, _painter: &Painter, _screen: Rect) {}

    /// Paints one window's decoration, below its content.
    fn paint_decoration(&mut self, _painter: &Painter, _placement: &Placement) {}

    /// Whether the chrome is about to show what windows hold (an overview's
    /// live thumbnails). Asked before each [`Shell::chrome`]. While it
    /// holds, the host copies the screen into a texture once the windows
    /// are drawn, a screen-sized copy each frame, so it is off by default.
    fn wants_window_pictures(&self) -> bool {
        false
    }

    /// Where the windows are copied, given before each [`Shell::chrome`]:
    /// `Some` while [`Shell::wants_window_pictures`] holds (from the second
    /// frame it does; the texture is made in the first), `None` otherwise.
    fn window_pictures(&mut self, _pictures: Option<WindowPictures>) {}

    /// The windows of the GPUI app started with [`Compositor::gpui`](crate::Compositor::gpui), as
    /// the frames it last drew. Called every frame, right before the chrome is
    /// built; paint a picture with [`Painter::image`], and send the
    /// app pointer and key events through `pictures.handle`.
    #[cfg(feature = "gpui")]
    fn gpui_pictures(&mut self, _pictures: &GpuiPictures) {}

    /// Shows the chrome above all windows. `elapsed_ms` counts from start.
    fn chrome(&mut self, _canvas: &Canvas, _elapsed_ms: u32) {}

    /// Paints what the agent says it is doing beside its cursor, whose tip
    /// is `at`.
    fn paint_agent_label(&mut self, _painter: &Painter, _at: Pos2, _label: &str) {}

    /// Areas to blur under the chrome this frame, bottom to top. Called right
    /// after [`Shell::chrome`], so it can report panels laid out there.
    fn blur_regions(&self) -> Vec<Blur> {
        Vec::new()
    }

    /// Time until the next frame, given how the output refreshes; for
    /// example longer in a low power mode (see [`OutputTiming::interval_for`]).
    /// Clamped to 4 ms–1 s. The default renders once per refresh.
    fn frame_interval(&self, timing: &OutputTiming) -> Duration {
        timing.refresh_interval()
    }

    /// The command line for launching `app` as a Wayland client.
    fn spawn_argv(&mut self, app: &str) -> Vec<String> {
        vec![app.to_owned()]
    }

    /// Commands queued since the last call.
    fn take_commands(&mut self) -> Vec<Command> {
        Vec::new()
    }

    /// A runtime client (see [`Command::Runtime`]) exited: `argv` is the
    /// command it was started with, and `success` whether it exited with
    /// status 0. For a client the shell relies on, such as a lock screen
    /// whose exit means "unlocked" and whose crash means "still locked".
    fn runtime_exited(&mut self, _argv: &[String], _success: bool) {}

    /// Accessibility nodes the shell adds under windows: buttons it paints
    /// on title bars, or a tree an out-of-process program registered.
    /// Called whenever the tree is built.
    fn access_subtrees(&mut self) -> Vec<a11y::Subtree> {
        Vec::new()
    }

    /// An accessibility action on one of the shell's [`a11y::Subtree`]
    /// nodes, from a screen reader or [`Command::Act`]. `node` is the
    /// subtree's own ID.
    fn access_action(
        &mut self,
        _window: WindowId,
        _node: accesskit::NodeId,
        _action: accesskit::Action,
        _value: Option<&str>,
    ) {
    }

    /// The tree asked for with [`Command::Describe`].
    fn described(&mut self, _request: u64, _tree: a11y::Snapshot) {}

    /// The frame asked for with [`Command::Capture`].
    fn captured(&mut self, _request: u64, _frame: Result<Capture, String>) {}

    /// The input that follows is synthetic (`true`: injected with
    /// [`Command::Input`] or [`Command::Act`], or an action from an AT-SPI
    /// client) or comes from the seat (`false`). Called when that changes.
    /// A shell can refuse to let synthetic input confirm what only a person
    /// should, such as powering off.
    fn input_source(&mut self, _synthetic: bool) {}

    /// A Wayland client's focused text field asked for text input
    /// (`Some`), or the one that had stopped (`None`). An on-screen keyboard
    /// shows itself here; while a field is active, [`Input::Text`](crate::Input::Text) reaches it
    /// as committed text rather than as key presses, so characters the
    /// keymap lacks still arrive.
    fn text_input(&mut self, _field: Option<TextField>) {}

    /// A client said something new about one of its windows.
    fn window_hint(&mut self, _window: WindowId, _hint: WindowHint) {}

    /// A client rang the system bell (`xdg_system_bell_v1`), from one of
    /// its windows or from none, as a terminal does on `\a`.
    fn bell(&mut self, _window: Option<WindowId>) {}

    /// A client asked for `window` to be brought forward and given the
    /// keyboard (`xdg_activation_v1`), with a token from a recent user
    /// action: a click in another app's link, a notification's button, or a
    /// launch through [`Command::Launch`]. Requests without one never reach
    /// the shell, so a window cannot steal focus on its own. By default the
    /// window is focused; a shell may instead mark it as wanting attention.
    fn activate(&mut self, window: WindowId) {
        self.focus(window);
    }

    /// A visible surface asked the session to stay awake
    /// (`zwp_idle_inhibit_v1`, a playing video), or the last such surface
    /// went away or out of sight. A shell that dims or locks the screen
    /// after a while of no input should wait while this is `true`.
    fn idle_inhibited(&mut self, _inhibited: bool) {}

    /// A screen locker (swaylock, through `ext_session_lock_v1`) locked the
    /// session, or unlocked it. While locked the compositor shows only the
    /// locker's surface and sends it every key and pointer event; the
    /// shell's shortcuts, gestures and chrome get none. If the locker dies
    /// without unlocking, the session stays locked until another locker
    /// unlocks it.
    fn session_locked(&mut self, _locked: bool) {}

    /// The shell's workspaces in order, for pagers outside it
    /// (`ext_workspace_v1`, waybar's workspaces module). Asked every frame
    /// while a pager is connected; none by default.
    fn workspaces(&self) -> Vec<WorkspaceInfo> {
        Vec::new()
    }

    /// A pager asked to show the workspace with this [`WorkspaceInfo::id`].
    fn activate_workspace(&mut self, _id: &str) {}

    /// Whether `window` may take the keys the shell otherwise takes
    /// (`zwp_keyboard_shortcuts_inhibit_manager_v1`) while it has the
    /// keyboard: a virtual machine or remote desktop viewer passes Super and
    /// Alt+Tab on to the machine it shows. Asked when it asks; allowed by
    /// default, as other compositors do. Clicking another window, or
    /// switching virtual terminals, always gets out.
    fn inhibit_shortcuts(&mut self, _window: WindowId) -> bool {
        true
    }

    /// Windows drawn by the topmost Skydive overlay GPUI app started with
    /// [`Compositor::skydive_overlay`](crate::Compositor::skydive_overlay).
    #[cfg(feature = "gpui")]
    fn skydive_overlay_pictures(&mut self, _pictures: &GpuiPictures) {}

    /// Called when Skydive becomes active (from the global toggle hotkey or
    /// [`Command::StartSkydive`]).
    fn skydive_started(&mut self) {}

    /// Called immediately when the compositor stops an active Skydive session
    /// (physical double-Escape, global hotkey, Stop button, or
    /// [`Command::StopSkydive`]).
    fn skydive_stopped(&mut self, _reason: StopReason) {}

    /// While Skydive runs, the person took the pointer or the keyboard over
    /// (`true`), or has let go of both for a moment (`false`). In between,
    /// injected input is dropped.
    fn skydive_taken_over(&mut self, _taken: bool) {}
}
