# mcsapi-compositor

A Smithay Wayland compositor host for mcsapi desktops. It owns the display,
the Wayland socket, rendering and input; a desktop shell plugs in through the
`Shell` trait and decides placements, shortcuts, title-bar behavior, and
paints its wallpaper, decorations and chrome on a canvas
([`mcsapi-canvas`](../mcsapi-canvas)).

Windows are Wayland clients connecting to the socket, asked to use server-side
decorations through xdg-decoration.

Wayland protocols are listed under [Protocols](#protocols). The session runs nested in a window of the current X11 or Wayland session
(Smithay's winit backend, GLES renderer, and a small painter for the canvas), or,
with the `kms` feature, on the bare seat: every connected display through
DRM/KMS and GBM ([Several displays](#several-displays)), displays plugged in or out
followed as they come and go, input from libinput, and the GPU and
input devices taken through libseat (logind or seatd) and given back on a VT
switch (Ctrl+Alt+F1–F12). The bare seat is used when neither `WAYLAND_DISPLAY`
nor `DISPLAY` is set; `MCSAPI_BACKEND=kms` or `=winit` decides instead. On the
bare seat each frame is drawn offscreen and copied to the scanout buffer, so
every layer comes out the same as nested; `MCSAPI_OFFSCREEN=1` takes the same
path in a window, to compare the two. The display is driven by the GPU the
firmware started on, or by the one `MCSAPI_DRM_DEVICE` names
(`/dev/dri/card1`); once that card is given to a virtual machine, by the next
GPU on a bus, usually the one built into the CPU, before the firmware's
framebuffer.

By default the bare seat draws on the processor and on the GPU, as evenly by the
time each takes as what can move between them allows (`Renderer::Both`). The GPU
has what it is good at: the clients' windows, which it takes as they are, blurs, and the copy to
the screen. The processor has text and widgets: the shell's GPUI windows, which
are drawn in the compositor with Mesa's lavapipe, and the runtime clients
(panels, a lock screen), which start with the variables of
`Renderer::environment`. Layers of the canvas that either can draw, such as the
wallpaper and the decorations, go to the one that was busy for less time lately,
and a large one is divided between the two:
the GPU says how long it took by its own clock (`GL_EXT_disjoint_timer_query`),
the processor's time is the compositor thread's and the GPUI windows'. What the
processor draws of them it draws with llvmpipe, and the GPU shows it as a
picture. The processor never takes more than half of the time between two
frames, so a slow one makes no frame late. Text and widgets stay with it even
when it is the busier one: GPUI has one device for the whole process. Beside a
fast GPU the processor then draws for longer than half of the time.

Where the GPU cannot draw (a virtual machine's plain card, a firmware's
framebuffer, a card that a virtual machine was given), the processor draws all
of it with llvmpipe and the card only scans out what it drew. A GPU that tells
no times draws every layer of the canvas.

`MCSAPI_RENDERER=software`, `=gpu` or `Compositor::renderer` (which wins over
the variable) gives the whole frame to one of the two, to compare them. Clients
draw on the GPU either way, where there is one: with `software` the GPU copies
what changed in their dma-bufs to memory, where the processor takes it from.
Where there is no GPU that draws, no `zwp_linux_dmabuf_v1` is offered and
clients draw into shared memory. A nested session draws on the processor unless
the variable says otherwise.

The log names what drew (`drawing renderer=… rendering=…`), what clients may
draw on (`clients may draw on the GPU gpu=…`), and once an hour how long each of
the two took (`who drew: processor 49 %, card 51 %; …`), every five seconds with
`RUST_LOG=mcsapi_compositor::frames=debug`.

Drawing only what changed: nothing is drawn while nothing on screen changes,
and the cursor is drawn over the offscreen frame as it is copied, not into it.
Moving the pointer or a client's commit builds the chrome's pass, so a highlight under the pointer still shows; when it and the
windows' placements come out as on the frame before, only what the clients'
surfaces damaged is redrawn, clipped to the box around it, and only that box,
the areas the cursor left and reached, and what the screen buffer missed since
it was last shown (its age) are copied, on the bare seat as nested. The chrome's
and the decorations' meshes are compared with the last
frame's one by one, and the box round those that differ joins the surfaces'
damage: a highlight under the pointer, a typed letter in the palette, a caret blinking, redraw that box and nothing else. A pointer move
over a client, or over chrome that does not change under it, costs two
cursor-sized copies, and a keystroke in a terminal redraws the few cells it
changed. A blur within reach of the change redraws the whole blur; a window
that moves or changes size, or a picture that is new
redraws the whole frame. This matters most where
the CPU draws (Mesa's llvmpipe).
`RUST_LOG=mcsapi_compositor::frames=debug` counts the frames that only moved
the cursor as `cursor_only`, and with `MCSAPI_PASS_TIMES=1` also prints where
each frame's time went, pass by pass (it waits for the drawing to finish after
each pass, so the frames are slower while it is on). Where the processor
draws, a blur takes the region down to a quarter at once and doubles it back
with one bilinear tap (`MCSAPI_BLUR=full` keeps the eight-tap passes).

Effects: shells can ask for frosted-glass panels by returning areas from
`Shell::blur_regions`; the host blurs what is behind them (dual Kawase, with
rounded corners) before painting the chrome, and the panel's own fill alpha
sets how much shows through. Frames follow the refresh rate of the monitor the
session window is on; `Shell::frame_interval` can slow them down, and
`OutputTiming::interval_for` picks a rate the display shows evenly (any rate
with VRR, a whole number of refreshes without; declare VRR with
`Compositor::vrr`, since a nested session cannot detect it).

Live window pictures: while `Shell::wants_window_pictures` holds, the host
copies the screen into a texture once every window is drawn and before the
panels and chrome are, and hands it over with `Shell::window_pictures`, so an
overview can draw what each window shows (`WindowPictures::uv` maps a window's
frame onto it). It costs a screen-sized copy each frame, so it is off unless asked for.

Window motion: a placement's `motion` draws the window somewhere else, or
faded, for the frame (`Motion::shown`, `Motion::opacity`), so a shell can
grow an opening window in or glide a retiled one to its new place. The
decoration and the client's surfaces are stretched
from `frame` to `shown`, nothing is laid out again, and the client and input
stay where `frame` and `client` say. A moving window gets no blur behind it.

Accessibility: the host merges what the chrome named on its canvas, what the
GPUI windows painted on it say is in them, a node per window and any
`Shell::access_subtrees` (title-bar buttons, nodes an out-of-process program
registered) into one AccessKit tree with IDs that stay the same while an element exists. With the default
`atspi` feature it is published over AT-SPI for screen readers, and
screen-reader actions come back through the same paths as real input.

Computer use: `Command::Describe` returns that tree flattened
(`a11y::Snapshot`), `Command::Capture` reads back a frame, `Command::Act`
performs an accessibility action on an element, and `Command::Input`
injects pointer and keyboard input into the seat. Act and Input run one per
frame, so each click lands on what the last one drew, and a Describe or
Capture queued after them sees their result. While one runs,
`Shell::input_source(true)` tells the shell the input is synthetic, so it
can refuse to let an agent confirm what only a person should.

What was missing at first. The change that finishes a point ticks it and leaves
it here:

- [x] Displays that extend the desktop rather than mirror it
      ([Several displays](#several-displays)).
- [x] `linux-dmabuf`, on the bare seat of a machine with a GPU that draws.
- [ ] Direct scanout of client buffers.
- [ ] XWayland. X11 apps come through `xwayland-satellite`.
- [ ] Popup grabs.
- [ ] The cursor shape that a GPUI window of the shell's own asks for
      ([below](#gpui-inside-the-compositor)).

## Several displays

Each display is told apart by what its EDID says (`DisplayIdentity`), and the
shell hears of them through `Shell::set_displays`, the main one first, each
with its modes and the area it shows. Until the shell asks for more, they all
show the same picture, scaled to fit. `Command::Displays` carries a
`DisplayLayout`: whether to mirror, and for each display its mode, its place,
or that it is off. The screen then spans them all from `(0, 0)`, and each shows
its own part at its own refresh rate. Displays never cover each other and
always touch, so a place with a gap or an overlap is moved to the nearest one
without (`DisplayLayout::beside`), and the pointer stays on a display. Panels,
the lock screen, `wl_output`, `wlr-output-management` and screenshots know each
display. Where a display refuses a mode, it gets the one it prefers of the rest.

`MCSAPI_DISPLAYS=1600x900,1280x1024` splits a nested window into displays of
those sizes side by side, to try a shell on several without having them.

## Protocols

Core and windows: `wl_compositor`, `wl_subcompositor`, `wl_shm`, `wl_seat`
(keyboard and pointer), `wl_output` with `zxdg_output_manager_v1`,
`xdg_wm_base` (toplevels and popups), `zxdg_decoration_manager_v1` (always
server-side).

Buffers and surfaces: `wp_viewporter`, `wp_fractional_scale_v1` (every
surface is told scale 1, which is what the compositor draws at),
`wp_single_pixel_buffer_v1`, `wp_alpha_modifier_v1`, and the hints
`wp_content_type_v1` and `wp_tearing_control_v1`, recorded per surface; frames
stay in step with the refresh either way. `ext_background_effect_manager_v1` blurs what is
behind the region a client asks for (a translucent terminal or bar), with
the same blur as `Shell::blur_regions`.

Window hints, passed to `Shell::window_hint`: parents from
`xdg_toplevel.set_parent` and `zxdg_exporter_v2`/`zxdg_importer_v2`
(xdg-foreign), modal dialogs from `xdg_wm_dialog_v1`, icons from
`xdg_toplevel_icon_manager_v1`, tags and descriptions from
`xdg_toplevel_tag_manager_v1`. `xdg_system_bell_v1` rings `Shell::bell`.
`xdg_activation_v1` reaches `Shell::activate` only with a token the client
that had the keyboard asked for, one the shell vouches for
(`Shell::may_come_forward`, for an app whose tray icon was clicked), or the
one a launch puts in `XDG_ACTIVATION_TOKEN`, so windows cannot steal focus.

Input and clipboard: `wl_data_device_manager` (clipboard and drag and drop;
the compositor keeps a copy of each selection's text, HTML, file lists and
one picture, and serves it once the client that copied it has gone, and
the chrome copies and pastes like any client),
`zwp_primary_selection_device_manager_v1` (middle-click paste),
`zwp_pointer_gestures_v1`, `zwp_text_input_manager_v3` (see
`Shell::text_input`), `zwp_relative_pointer_manager_v1` and
`zwp_pointer_constraints_v1` (games and remote desktops lock or confine the
pointer while it is over them and focused), `wp_pointer_warp_v1` (a client
may move the pointer only within its own surface while it has it), and
`zwp_tablet_manager_v2` (pens over clients; over the chrome
a pen moves the pointer, its tip and buttons click).
`zwp_keyboard_shortcuts_inhibit_manager_v1` passes the shell's shortcuts to
a focused client that asks, if `Shell::inhibit_shortcuts` allows it.

Input methods: `zwp_input_method_manager_v2` (fcitx5, squeekboard) edits the
focused `zwp_text_input_v3` field: it hears the field's surrounding text and
content type, and its preedit, commits and deletions go back to the field.
Its keyboard grab gets the seat's keys after the shell's shortcuts, and its
candidate popup is drawn under the field's cursor, above everything but a
session lock. One input method is connected at a time.

Cursors: `wp_cursor_shape_manager_v1` and cursor surfaces. Named shapes, and
the arrow over the chrome, come from the
XCursor theme in `XCURSOR_THEME` at `XCURSOR_SIZE`; the compositor paints its
own arrow when there is no theme. A client's cursor surface over 256 pixels
across or down, or away from the pointer, is not drawn: the arrow is.

A window is drawn, and takes clicks, only inside `Placement::client`, whatever
the size of its buffers and subsurfaces. That cuts the shadow a client draws
around itself too. Its popups may leave it.

Idle: `ext_idle_notifier_v1` tells clients when the seat has been idle, and
`zwp_idle_inhibit_manager_v1` keeps it awake while an inhibiting surface is
on screen, reported through `Shell::idle_inhibited` (a video player
playing).

Desktop components from other projects: `zwlr_layer_shell_v1` (bars,
wallpapers, launchers, notifications such as waybar, swaybg, fuzzel, mako
and slurp). Background and bottom surfaces sit under windows, top ones with
runtime panels under the chrome, overlay ones above it; exclusive zones reach
`Shell::set_reserved` together with runtime panels. A surface that asks for
the keyboard exclusively on the top or overlay layer gets it, and one that
asks on demand gets it when clicked, after the shell's shortcuts.

Tools that drive the session: `ext_data_control_manager_v1` and
`zwlr_data_control_manager_v1` (wl-copy, clipboard managers),
`zwp_virtual_keyboard_manager_v1` (wtype; keys go straight to the focused
client) and `zwlr_virtual_pointer_manager_v1` (wayvnc, wlrctl; the same path
as a mouse, reported to `Shell::input_source` as synthetic).

Window lists and pagers: `ext_foreign_toplevel_list_v1` and
`zwlr_foreign_toplevel_manager_v1` list every window,
with title, app ID, parent, focus and maximized state, and let a taskbar
focus (`Shell::activate`), close, maximize or minimize one
(`Shell::client_request`). `ext_workspace_manager_v1` shows what
`Shell::workspaces` lists and passes activation to
`Shell::activate_workspace`.

Frame timing: `wp_presentation` reports when a commit reached the screen,
on the bare seat with the vblank's timestamp and counter; `wp_fifo_manager_v1`
and `wp_commit_timing_manager_v1` (Mesa's Vulkan FIFO mode, video players)
hold commits until the previous one was shown or the requested time. A
hidden window's FIFO barriers still clear every frame.

The display: `zwlr_output_manager_v1` (wlr-randr, kanshi) lists the output;
a configuration that keeps it as it is succeeds and any other fails, since
there is one output at one mode, which every display mirrors. `zwlr_output_power_manager_v1` (wlopm,
swayidle) turns it off, with DPMS on the bare seat, and nothing is drawn
until it is back on. `zwlr_gamma_control_manager_v1` (gammastep, wlsunset)
sets the bare seat's gamma ramp, on every display, for one client at a
time; nested it fails.

Screen capture: `ext_image_copy_capture_manager_v1` with output and window
sources (`ext_output_image_capture_source_manager_v1`,
`ext_foreign_toplevel_image_capture_source_manager_v1`), and
`zwlr_screencopy_manager_v1` (grim, wf-recorder, wayvnc,
xdg-desktop-portal-wlr). Captures go into `wl_shm` buffers, or dma-bufs on
the bare seat, from the next frame, with or without the pointer. A Wayland
client's window is drawn on its own, so nothing covering it on screen is in
the picture, and neither is the pointer.

Screen lockers: `ext_session_lock_v1` (swaylock, hyprlock). While locked,
only the locker's surface is shown and every key and pointer event goes to
it; the shell's shortcuts, gestures and chrome get none, and
`Shell::session_locked` says when it starts and ends. A locker that dies
leaves the session locked until another one unlocks it.

Windows ahead of time: a shell that starts a program before it is asked for
answers `Shell::window_waits` with a size. The program's window then draws
out of sight, and `Command::ShowWaiting` hands it to the shell already drawn.

Sandboxes: `wp_security_context_manager_v1` marks clients that connect
through a socket a sandbox (Flatpak) opened. They do not see layer-shell,
data control, the virtual keyboard or pointer, input methods, the session
lock, the window lists and workspaces, screen capture, output management,
power and gamma, or the security context manager itself.

## Try it

```console
$ cargo run -p mcsapi-compositor --example tiling -- foot clock
```

Arguments are programs, spawned with
`WAYLAND_DISPLAY` set to the session. Super+Enter opens foot, 
Super+J/K move focus, Super+Space promotes, Super+1…4 switch
workspaces, Super+Q closes, Super+B toggles the frosted dock's blur, Super+L
toggles a ≤30 fps low power mode, Super+Escape quits.

## Hot reload in a nested instance

Run a nested session that picks up code changes while it keeps running:

```console
$ cargo install --locked dioxus-cli@0.7.10   # once
$ dx serve --hot-patch --platform linux -p mcsapi-compositor --example tiling \
    --features hotpatch --args clock
```

Edit a `Shell` method in `examples/tiling/` (placements, keys, painting,
chrome) and save: about a second later the window draws with the new code.
The window, its Wayland clients and the shell's state stay alive. This is
[Subsecond](https://crates.io/crates/subsecond) hot-patching, wired in through
the `hotpatch` feature:

- Wrap the shell in `Hot` (`Compositor::new(Hot(shell))`). Each call into
  the shell then goes through Subsecond's jump table and runs the newest
  version. Without the feature, or in release builds, `Hot` is a plain
  pass-through and nothing extra is compiled in.
- `Compositor::run` connects to `dx serve` for patches; run normally, it
  does nothing.
- Only the binary's own crate is patched (the example, or a desktop's
  `main.rs` crate). Changes to a struct's fields, to this library or to
  other crates need a rebuild; press `r` in `dx serve` to restart.

Without the Dioxus CLI, `bacon nested` (from the root `bacon.toml`) rebuilds
and restarts the nested instance on every save of any workspace crate.

The nested window opens on whatever `WAYLAND_DISPLAY` or `DISPLAY` the
command starts with, so a terminal inside another session (an mcsapi one
included) nests the instance there.

## Using it

Implement `Shell` (only window bookkeeping and `placements` are required),
then:

```rust,ignore
let mut compositor = Compositor::new(shell).size(1600, 900);
let remote = compositor.remote(); // run jobs on the shell from other threads
compositor.launch("foot").run()?;
```

Building needs `libxkbcommon-dev`. Running needs EGL/GLES drivers (Mesa's
llvmpipe works, also under Xvfb).

## GPUI inside the compositor

Runtime clients are separate processes, so their windows sit beside the
chrome, not in it. A decoration, a wallpaper or a bar that the chrome draws
itself cannot come from one. With the `gpui` feature the compositor can also
run a GPUI app in its own process, through [`smithay-gpui`](../smithay-gpui):
the app's windows are drawn offscreen on the processor and arrive as
textures.

```rust,ignore
let compositor = Compositor::new(shell).gpui(|cx| {
    cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyBar)).ok();
});
```

Every frame, before the chrome is built, the shell is handed
`Shell::gpui_pictures`: each window as a picture to paint with
`Painter::image`, and a `Handle` to send the app pointer events, key events,
resizes and closes. Claim the pointer over the picture with
`Shell::chrome_wants_pointer`, as for any chrome. The app's frames wake the
compositor themselves, so a shell whose chrome is only GPUI can return
`false` from `Shell::needs_frame` and cost nothing while nothing moves.

What a view gives a role (`div().id(..).role(..).aria_label(..)`) is in the
accessibility tree where its picture is painted, so a screen reader and
`Command::Describe` find it. An action on it becomes a click, or typing over
what is in a field, sent as injected input: the shell can tell it from the
person's hand, and one on something covered or scrolled away is dropped.

`cargo run -p mcsapi-compositor --features gpui --example gpui_bar -- foot`
shows a clickable GPUI bar over a Wayland client.

## GPUI runtime clients

GPUI draws only into windows it opens itself, as an ordinary Wayland client,
and has no layer-shell, so a shell cannot paint GPUI inside the compositor.
Instead the compositor starts GPUI programs as runtime clients, on a private
connection it creates with a socket pair and hands over as `WAYLAND_SOCKET`.
Their toplevels get the role they were started with, not one they ask for:

```rust,ignore
use mcsapi_compositor::{Edge, Role, RuntimeClient};

let panel = Role::Panel { edge: Edge::Top, size: 32, keyboard: false };
compositor
    .runtime(RuntimeClient::new(["my-gpui-panel"], panel).restart(true))
    .runtime(RuntimeClient::new(["my-gpui-launcher"], Role::Overlay))
    .run()?;
```

- `Role::Panel` sits on its edge above windows and below the shell's chrome,
  and its strip is passed to `Shell::set_reserved` to keep windows out.
- A panel's `xdg_popup`s (its menus) hang over the windows and the chrome,
  get the pointer where they are, and end when a press lands anywhere else.
- `Role::Overlay` covers the output above the chrome and gets every key and
  pointer event while mapped.
- `Role::App` is managed like any other window.

The child also gets `MCSAPI_ROLE` (`app`, `panel` or `overlay`). A shell can
start one at run time with `Command::Runtime`. A client with `restart` comes
back when it exits, unless it ran for less than two seconds.
