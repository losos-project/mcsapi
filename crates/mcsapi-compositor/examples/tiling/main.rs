//! A minimal tiling session on mcsapi's `Desktop`: tall layout, title bars,
//! and Super shortcuts.
//!
//! ```console
//! $ cargo run -p mcsapi-compositor --example tiling -- foot
//! ```
//!
//! For a nested instance that hot-patches as you edit these files, run it
//! under the Dioxus CLI instead (see the crate README):
//!
//! ```console
//! $ dx serve --hot-patch -p mcsapi-compositor --example tiling --features hotpatch
//! ```
//!
//! Arguments are apps to launch. Keys: Super+Enter launches foot, Super+J/K
//! move focus,
//! Super+Space promotes, Super+1…4 switch workspaces, Super+Q closes,
//! Super+B toggles the frosted dock's blur, Super+L toggles a ≤30 fps low
//! power mode, Super+Escape quits.

mod layout;
mod paint;
mod shell;

use std::collections::BTreeMap;

use mcsapi::{Desktop, WindowId, WorkspaceId};
use mcsapi_compositor::{Command, Compositor, Hot, canvas::Theme};

struct Tiling {
    desktop: Desktop,
    titles: BTreeMap<WindowId, String>,
    next: u64,
    size: (i32, i32),
    theme: Theme,
    commands: Vec<Command>,
    blur: bool,
    low_power: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The host reports through `tracing`; without a subscriber its warnings
    // (a client that cannot start, a failed render) would go nowhere.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
        .init();
    let shell = Tiling {
        desktop: Desktop::new((1..=4).filter_map(WorkspaceId::new))?,
        titles: BTreeMap::new(),
        next: 0,
        size: (1280, 800),
        theme: Theme::default(),
        commands: Vec::new(),
        blur: true,
        low_power: false,
    };
    // `Hot` lets `dx serve --hot-patch` swap in edited `Tiling` methods live.
    let mut compositor = Compositor::new(Hot(shell)).title("mcsapi tiling");
    for app in std::env::args().skip(1) {
        compositor = compositor.launch(app);
    }
    compositor.run()
}
