# mcsapi

A small Rust scaffold for xmonad-like desktop policy on
[Smithay](https://smithay.github.io/). `mcsapi-compositor` turns it into a runnable
(nested) Wayland compositor; see `cargo run -p mcsapi-compositor --example tiling`.

## Workspace layout

This repository is a Cargo workspace. Every directory under `crates/` is a
member:

| Crate | Path | Purpose |
| --- | --- | --- |
| `mcsapi` | `crates/mcsapi` | Desktop policy, layouts, and the GPUI workspace bar behind the `gpui` feature (the original library). |
| `mcsapi-theme` | `crates/mcsapi-theme` | Theming engine: theme files, derived component tokens, and exports for the freedesktop appearance settings, GTK settings, cursors, Android resources and JSON. No dependencies, so any process can read the theme. |
| `mcsapi-ui` | `crates/mcsapi-ui` | What apps share whichever toolkit draws them: control variants and sizes (`controls`), dialog buttons (`dialog`), and the `Result` apps report failures with (`error`): a miette report that names the documentation section explaining it, which `ErrorDialog` (an alert dialog) or the inline `ErrorAlert` in `mcsapi-components-gpui` draws with a "Learn more" button, offline copy first. |
| `mcsapi-runtime` | `crates/mcsapi-runtime` | Separate runtime for running apps: app registration and instance lifecycle. Starter. |
| `mcsapi-components-gpui` | `crates/mcsapi-components-gpui` | Component library for mcsapi apps as native GPUI elements, behind its `gpui` feature: buttons, forms, navigation, overlays, typography, and mcsapi's own error alert and dialogs. Buttons, toggles, badges, switches, alerts, separators, labels, progress bars and tooltips are drawn by Zed's `ui` components; `Assets` serves the icons they draw. |
| `mcsapi-zed-ui` and friends | `crates/mcsapi-zed-*` | Zed's GPUI component stack, copied from [Sonne](https://github.com/dasmatus/sonne) under GPL-3.0-or-later with Zed's library names: `ui`, `component`, `menu`, `ui_macros`, `icons` (with the SVGs embedded) and `theme`. The theme crate has no registry or JSON themes; `theme::theme_from_mcsapi` builds Zed's `ThemeColors` from an mcsapi theme's tokens. Behind each crate's `gpui` feature. |
| `mcsapi-gallery` | `crates/mcsapi-gallery` | Widget gallery in a GPUI window (`--features gpui`): every shell widget and component with its variants and states, under switchable themes. |
| `x2mcsapi` | `crates/x2mcsapi` | Adapter that restyles foreign apps (web pages and Electron via an injected script, GTK 3/4, libadwaita, Qt Widgets and Kvantum) from the shell `Theme`, so they look coherent with derisk. |
| `mcsapi-mcp` | `crates/mcsapi-mcp` | Stateless MCP server exposing desktop policy as `simulate` and `arrange` tools over Streamable HTTP. |
| `mcsapi-compositor` | `crates/mcsapi-compositor` | Smithay Wayland compositor host: runs a desktop shell (the `Shell` trait) with Wayland clients. Nested (winit) backend, and DRM/KMS on a bare seat with the `kms` feature. |
| `mcsapi-shell` | `crates/mcsapi-shell` | The `Shell` trait a desktop shell implements to run under `mcsapi-compositor`, and the types it speaks: placements, commands, presses, gestures, workspaces, Enhanced Assistance. |
| `mcsapi-protocols` | `crates/mcsapi-protocols` | The Wayland protocols the compositor speaks beyond Smithay's: outputs, window and workspace lists, capture, input methods, apps' menus, background blur and tearing. Each is a state type and a handler trait. |
| `mcsapi-global-menu` | `crates/mcsapi-global-menu` | An app's menus in the desktop's top bar, over a Wayland protocol of mcsapi's own (`mcsapi_global_menu_v1`) that sandboxed apps can use as well. Holds the menus, the protocol and the app's side; `MenuBar` in `mcsapi-components-gpui` is what a GPUI app draws, which shows the menus in the window on a desktop without them. The compositor passes them to the shell as `WindowHint::Menus`, and the shell answers with `Command::PickMenuItem`. Menus that Qt and GTK apps publish on the session bus reach it as `WindowHint::BusMenu`, which says where on the bus they are, once `Compositor::bus_menus` asks for them. |
| `mcsapi-scene` | `crates/mcsapi-scene` | What a frame is drawn with: the canvas painter, the blur, the cursor and the damage between frames. |
| `mcsapi-kms` | `crates/mcsapi-kms` | The bare seat behind the compositor's `kms` feature: DRM/KMS output, libinput input and seat access through libseat. |
| `mcsapi-gl` | `crates/mcsapi-gl` | The OpenGL that `mcsapi-scene`, `mcsapi-protocols` and `mcsapi-compositor` draw with, as safe calls over [glow](https://docs.rs/glow) in the context of Smithay's renderer. With the `gbm` feature it also opens that renderer on a GBM device, for `mcsapi-kms`. |
| `mcsapi-client-memory` | `crates/mcsapi-client-memory` | Copies pictures out of and into the shared memory of Wayland clients, which the client can change or cut short at any moment. |
| `mcsapi-a11y` | `crates/mcsapi-a11y` | One accessibility tree out of the shell chrome, the title bars and the apps' own trees, and with the `atspi` feature the AT-SPI bridge that publishes it. |
| `mcsapi-canvas` | `crates/mcsapi-canvas` | What a compositor's chrome is painted on: boxes, borders, shadows, lines and pictures in layers, what the pointer is on, and the names a screen reader is told. Turns them into triangles and draws none itself. Text and controls are GPUI's, painted as pictures. |
| `smithay-gpui` | `crates/smithay-gpui` | GPUI inside a Smithay compositor, behind its `gpui` feature: a GPUI platform with no display server. A `Runtime` runs a GPUI app on a thread of its own, draws every window offscreen on the processor, and hands the compositor each picture as RGBA, taking pointer and key events back. `mcsapi-compositor`'s `gpui` feature turns the pictures into textures for the shell's chrome. |
| `mcsapi-hardened-malloc` | `crates/mcsapi-hardened-malloc` | GrapheneOS's [hardened_malloc](https://github.com/GrapheneOS/hardened_malloc) as a `#[global_allocator]`. Links the system's `libhardened_malloc.so` (set `HARDENED_MALLOC_LIB_DIR` if the linker cannot find it), so a process the OS already preloads it into keeps one heap, and frees through `free_sized` so a wrong length aborts. |

Shared package metadata and dependency versions live in the root
`Cargo.toml` under `[workspace.package]` and `[workspace.dependencies]`; a new
crate inherits them with `version.workspace = true` and `dep.workspace = true`.

`mcsapi-runtime` does not depend on the UI toolkit, so apps may use any
toolkit and a compositor can use `mcsapi` without either starter crate.

## What is here (`mcsapi`)

- Distinct nonzero `WindowId` and `WorkspaceId` types.
- Fixed workspaces, unique window membership, focus cycling, promotion to the
  main pane, and moving windows between workspaces.
- Spiral (the default), tall, and monocle layouts using Smithay's logical-coordinate rectangles.
- Iterator-first APIs: ordered trees own state; window/workspace enumeration
  and lazy placement generation need no temporary collections. No `Vec`
  storage is used by mcsapi; upstream toolkits may use their own collections.
- An optional GPUI workspace bar with the theme's colors, rounded surfaces,
  active labels, and keyboard activation.

## Quick start

Requires Rust 1.100 or later. On Linux, Smithay needs the xkbcommon development
library (`libxkbcommon-dev` on Debian/Ubuntu).

```rust
use mcsapi::{Desktop, Geometry, WindowId, WorkspaceId};

fn main() -> Result<(), mcsapi::Error> {
    let mut desktop =
        Desktop::new((1..=9).map(|id| WorkspaceId::new(id).unwrap()))?;
    desktop.insert(WindowId::new(1).unwrap())?;
    desktop.insert(WindowId::new(2).unwrap())?;
    desktop.focus_previous();
    desktop.promote_focused();

    let bounds = Geometry::new((0, 0).into(), (1920, 1080).into());
    for placement in desktop.active().arrange(bounds)? {
        // Apply this logical rectangle to the host's corresponding surface.
        println!("{}: {:?}", placement.window, placement.geometry);
    }
    Ok(())
}
```

Workspaces iterate by ID; the first supplied ID is initially active. Within a
workspace the main window comes first, then the other windows by ID. Insertion
focuses the new window. Focus wraps in this same order. Removing a focused window
focuses its next neighbor, wrapping when needed. IDs are assigned by the host:
do not reuse an ID while stale commands for it can still arrive.

`arrange` uses the workspace's layout, which defaults to spiral, and validates
bounds before returning an exact-size iterator. Spiral splits the remaining
area alternately left and top: the first window takes the left half, the next
the top half of the remainder, and so on, with the last window filling
whatever is left. Tall puts one window in the left half (half the width,
rounding down) and stacks the others on the right, distributing remainder
pixels from the top. A single window fills the output in every layout. For
tall with more than one window, a width under 2 or a stack taller than the
output returns `InsufficientSpace`, rather than emitting zero-sized tiles.
Monocle configures all windows to the same bounds; the host displays only the
focused one.

## Smithay integration boundary

The `mcsapi::smithay` re-export and `Geometry = Rectangle<i32, Logical>` use the
actual Smithay types, with no coordinate conversion or extra protocol wrapper.
Only `wayland_frontend` is enabled by default. A host can enable additional
Smithay features in its own dependency declaration.

The compositor host must implement:

1. Display/socket setup, protocol handlers, output discovery, seats, and input.
2. A mapping from `WindowId` to live surfaces/toplevels; call `insert` when a
   window is managed and `remove` when it is destroyed.
3. Keybindings calling the focus, promotion, workspace, and move methods.
4. XDG configure/commit handling, placement, focus synchronization, stacking,
   rendering, damage tracking, and repaint scheduling.

Policy state does not claim a surface is already configured, nor manage its
lifetime. A useful host starting point is Smithay's
[Smallvil example](https://github.com/Smithay/smithay/tree/v0.7.0/smallvil).
Floating windows, IPC, and session management are future
extensions, not implemented features.

## GPUI and widgets

Enable the native Wayland GPUI integration with `--features gpui`. On
Debian/Ubuntu its build prerequisites include `libwayland-dev`,
`libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libfontconfig1-dev`,
`libssl-dev`, and `libvulkan-dev`, plus a C/C++ compiler and `pkg-config`.
Runtime use also requires a display and compatible graphics drivers.
GPUI comes from its own repository (`github.com/zed-industries/gpui`), pinned
by revision in the workspace `Cargo.toml`, with `gpui_platform` choosing
Wayland or X11 at run time. A git dependency's `[patch]` section does not
reach the workspace that depends on it, so a workspace building GPUI repeats
the `calloop` patch from mcsapi's `Cargo.toml`, and pins `calloop` to the patched 0.14.3 with
`cargo update -p calloop@0.14.5 --precise 0.14.3` when the resolver picks a
newer release from crates.io.

`widgets::gpui_workspace_bar` draws the workspaces in a `mcsapi_theme::Palette`
and sends the requested ID to a host callback; apply it with
`Desktop::switch_to`. Selection has a text label, not only a color change.
Focus and Enter/Space activation work; host-level focus traversal remains the
host's responsibility. `mcsapi-compositor` publishes its chrome over AT-SPI; a
GPUI program out of process registers its own nodes with the shell (derisk's
`register_tree`).

Visual inspiration: [React Bits](https://reactbits.dev) (card emphasis),
[Aceternity UI](https://ui.aceternity.com) (workspace-like tabs), and
[shadcn/ui](https://ui.shadcn.com) (restrained composable controls). These are
original native widgets, not copied React implementations. No decorative
animations, pointer-following effects, or continuously ticking transitions are
introduced.

## Theming

`mcsapi-theme` describes how the desktop looks, once, for every toolkit:
a light or dark scheme, six colors (background, surface, foreground,
border, accent, destructive), fonts, icon and cursor themes, and a corner
radius. GPUI components (`Tokens::from_spec`), `x2mcsapi --theme` for web, GTK and Qt,
and the exports in `mcsapi_theme::export` all derive from it, so changing
the theme changes every app.

`x2mcsapi theme` writes one folder in `~/.themes` that GTK 3, GTK 4 and Qt
Widgets apps (through [Kvantum](https://github.com/tsujan/Kvantum)) all read.
GTK's part is adw-gtk3 in the theme's colours and corners if that is
installed. The folder's name has a hash of what is in it, because running GTK
apps load a theme only when the setting `gtk-theme` names another one.

Themes are small TOML files, `<id>.theme`, and may inherit from another:

```toml
name = "Dusk"
inherits = "derisk-dark"

[colors]
accent = "sky"        # a built-in accent name, or "#38bdf8"

[shape]
radius = 8
```

`Library::xdg("derisk")` finds them under `derisk/themes` in the XDG data
directories, user first; `derisk-dark`, `derisk-light` and
`derisk-high-contrast` are built in and can be shadowed. Accents are kept
at 3:1 contrast against the background (WCAG 1.4.11), darkened or
lightened only as far as needed. Unknown keys load with a warning, so
themes written for newer versions still work.

Sizes are written as a touchscreen needs them. A desktop that has none draws
with `Theme::compact()`, and everything gets smaller: `Measure::space`,
`Measure::text` and `Measure::control` in `mcsapi-components-gpui` give the
size for the theme's `Density`, and so do the GTK and Kvantum themes of
`x2mcsapi`. Apps use them in place of `px` for gaps, letters and the heights
of what can be pressed. No target gets lower than 24 px (WCAG 2.5.8).

## Touchpad gestures

`mcsapi-compositor` routes gestures from begin to end: `Shell::gesture` may
take a gesture at its begin (three-finger workspace swipes, say); otherwise it
goes to the chrome or to the Wayland client under the pointer through
`zwp_pointer_gestures_v1`. The chrome gets how far the fingers moved, as
scrolling. Under the nested winit backend only two-finger scrolling arrives
(winit drops pinch and swipe events on Linux), and its end is inferred after
50 ms without motion; a libinput backend gets all of them through the same path.

## Swipes from a screen's edge

`mcsapi-compositor` asks `Shell::hold_press` at every primary press that is not
on a panel. A shell that answers `Hold::Wait` is asked again at each motion,
and nobody gets the press until it says whose it is: `Hold::Take` gives it to
the shell, with the motion and the release after it, and `Hold::Give` gives it
to what it was on, from where it began. A press that ends while it waits is a
click. derisk tells a swipe that goes back from a tap this way.

## TypeScript bindings

[`bindings/node`](bindings/node) is a native Node.js addon (napi-rs) exposing
`Desktop`, the layouts, and typed errors to TypeScript, with generated
`index.d.ts` types. A TypeScript program can then drive workspace, focus, and
layout policy while the compositor host applies the placements. See its README
for build steps and usage.

## MCP server

`crates/mcsapi-mcp` serves mcsapi's policy to AI coding agents (Claude Code,
GitHub Copilot, or any MCP client) over Streamable HTTP:

```sh
cargo run -p mcsapi-mcp   # http://127.0.0.1:8787/mcp; set MCSAPI_MCP_ADDR to change
```

It is stateless: no `Mcp-Session-Id` is issued, nothing is stored between
requests, and `tools/list` or `tools/call` work without a prior `initialize`.
Each call carries everything it needs.

- `simulate` takes workspace IDs, an ordered list of operations (`insert`,
  `remove`, `focus`, `focus_next`, `focus_previous`, `promote_focused`,
  `switch_to`, `move_window`, `set_layout`), and optional output bounds. It
  replays them on a fresh `Desktop` and returns each workspace's windows in
  tiling order, focus, layout, the active workspace, and the placements. A
  new desktop uses `spiral` until `set_layout` changes it. A failing
  operation is reported by index with the library's error text.
- `arrange` lays out windows already in tiling order with `spiral`, `tall`, or `monocle`.

`.mcp.json` (Claude Code) and `.vscode/mcp.json` (VS Code and Copilot) point at
the default address, so start the server and the tools appear in either.

## Development

```sh
cargo fmt --all -- --check
cargo losos-rules --clippy --workspace --all-targets
cargo test --workspace
cargo run -p mcsapi --example desktop
cargo check --workspace --all-targets --features mcsapi/gpui
cargo test --workspace --features mcsapi/gpui
cargo doc --workspace --no-deps
```

For a nested desktop that hot-reloads while it runs, see
[mcsapi-compositor's README](crates/mcsapi-compositor/README.md#hot-reload-in-a-nested-instance):
`dx serve --hot-patch` patches the running instance on save in debug builds,
keeping its windows and state.

To rerun checks on save, install [bacon](https://dystroy.org/bacon/) once with
`cargo install --locked bacon`, then run `bacon` at the root. It reruns the
current job whenever a workspace crate changes. Jobs from `bacon.toml`:
`check` (default), `clippy` (`c`), `test` (`t`), `doc` (`d`), `example` (`e`),
`mcp` (`m`), which restarts the MCP server, and `nested` (`n`), which rebuilds
and restarts the nested tiling session. Start on one directly with
`bacon test` or `bacon nested`.

### Nix

`flake.nix` has a dev shell with the Rust toolchain, the Wayland, libinput,
GPU and windowing libraries, bacon, cargo-llvm-cov, cargo-audit and Node.js
for `bindings/node`. With [nix-direnv](https://github.com/nix-community/nix-direnv),
`direnv allow` enters it on `cd` (see `.envrc`).

```sh
nix develop                # the dev shell
nix build                  # mcsapi-mcp and x2mcsapi; also .#mcsapi-mcp, .#x2mcsapi
nix flake check            # rustfmt, clippy, tests and docs (default and GPUI), the example
nix flake update nixpkgs   # bump one input by name
```

The root is a virtual manifest, so features are named per crate
(`mcsapi/gpui`), or use `-p mcsapi --features gpui`.

The example is headless: it prints placements without requiring a GPU or
display.

## Code rules

No source file may pass 200 lines, so a person can read the code without help.
[CLAUDE.md](CLAUDE.md) lists this and the other rules, which are LosOS's, and
`bun nix/check-code.ts` checks them all (also the `code-rules` flake check and
workflow). What was there before is listed in `nix/`, and those lists only get
shorter: after fixing something, run the check that found it with `--update`.
`nix develop` has `cargo losos-rules`, which also runs Clippy with its lints.

## Design rules

`bun nix/check-code.ts` also fails gray text, a fixed colour, font or size, a
scrolling page without a `ScrollArea`, a tick box, and an address, a path or a
name written into the code. The tool is
[cargo-losos-rules](https://github.com/losos-project/common/tree/main/crates/cargo-losos-rules),
whose readme has every rule:

```console
$ nix run --inputs-from . common#cargo-losos-rules -- losos-rules --design
```

`nix/design-rules/<crate>.json` counts what was there before. A count may fall
and not rise, and `--update` writes the lower one down. What is meant to be so
goes under `allowed` there, with the reason.

## Releases

Every push to `main` that passes CI is published as a GitHub prerelease,
`nightly-<YYYYMMDD>T<HHMM>` after the commit's time in UTC, with the source as `mcsapi-<version>.tar.gz` and
a `SHA256SUMS`. Every day at 02:17 UTC `release.yml` also cuts a `weekly-`,
`monthly-` or `yearly-` release from the newest nightly when that cadence has
none yet this ISO week, month or year: the same commit and files under the
cadence's tag. Only a yearly release becomes GitHub's latest. These are the
cadences the OS releases on ([Release
cadences](https://github.com/losos-project/desktop/blob/main/docs/releases.md#release-cadences)),
and a tag is the version to pin mcsapi at. Each release is named with an
adjective and a verb that share a letter, from Oxford's word lists, and none
is edited once published (`.github/release`).

`lockfiles.yml` moves every lockfile to what its manifest allows each Monday
at 03:00 UTC, in one commit pushed straight to the default branch, where
CI checks it as any other push.

## API and performance principles

The [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html)
informs the typed IDs, private invariants, standard traits, explicit errors,
documented behavior, and borrowed/generic iterator interfaces. Unsafe code is
forbidden and public documentation is checked by the compiler.

The [Rust Performance Book](https://nnethercote.github.io/perf-book/) informs the
allocation-free placement iterator and deliberate separation of policy from
rendering. Owned trees still allocate when membership changes; they are not
claimed to outperform contiguous storage. Toolkit text/layout also allocates.
Desktop operations target small workspace/window counts: membership checks are
tree lookups, while focus traversal and finding a window's workspace visit
state as needed.

Measure representative release-build workloads (focus/workspace switching,
resize bursts, window churn, frame latency, allocations, and idle repainting)
before changing data structures or adding caches, parallelism, custom hashers,
inlining, or unsafe fast paths. Keep logical coordinates distinct from physical
pixels. There is no benchmark-backed speed claim in this scaffold.

Licensed under GPL-3.0-only; see [LICENSE](LICENSE).
