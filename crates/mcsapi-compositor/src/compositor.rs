//! A session's configuration and entry point.

use smithay::reexports::calloop::channel;

use crate::{Remote, host, hot, remote::Sent};
use mcsapi_scene::Renderer;
use mcsapi_shell::{Keysym, RuntimeClient, press::Modifiers, shell::Shell};

#[cfg(feature = "gpui")]
use mcsapi_shell::GpuiApp;

/// Session configuration and entry point.
pub struct Compositor<S> {
    pub(crate) shell: S,
    pub(crate) size: (i32, i32),
    pub(crate) title: String,
    pub(crate) vrr: bool,
    pub(crate) bus_menus: bool,
    pub(crate) launch: Vec<String>,
    pub(crate) runtime: Vec<RuntimeClient>,
    pub(crate) jobs: Option<channel::Channel<Sent<S>>>,
    pub(crate) renderer: Option<Renderer>,
    #[cfg(feature = "gpui")]
    pub(crate) gpui: Option<GpuiApp>,
    #[cfg(feature = "gpui")]
    pub(crate) enhanced_assistance_overlay: Option<GpuiApp>,
    pub(crate) enhanced_assistance_hotkey: Option<(Keysym, Modifiers)>,
}

impl<S: Shell + 'static> Compositor<S> {
    /// A compositor for `shell`, 1280×800 when nested.
    pub fn new(shell: S) -> Self {
        Self {
            shell,
            size: (1280, 800),
            title: "mcsapi".into(),
            vrr: false,
            bus_menus: false,
            launch: Vec::new(),
            runtime: Vec::new(),
            jobs: None,
            renderer: None,
            #[cfg(feature = "gpui")]
            gpui: None,
            #[cfg(feature = "gpui")]
            enhanced_assistance_overlay: None,
            enhanced_assistance_hotkey: None,
        }
    }

    /// Window size when nested.
    #[must_use]
    pub fn size(mut self, width: i32, height: i32) -> Self {
        self.size = (width, height);
        self
    }

    /// Title of the nested window.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// What draws the frame on the bare seat, over `MCSAPI_RENDERER`, which
    /// decides when this is not called; software when neither is. A Mesa
    /// without llvmpipe, or a card whose scanout will not take what it
    /// draws, falls back to the GPU with a warning.
    #[must_use]
    pub fn renderer(mut self, renderer: Renderer) -> Self {
        self.renderer = Some(renderer);
        self
    }

    /// Declares that the output has variable refresh rate, for example when
    /// the parent session drives a VRR monitor. Nested sessions cannot detect
    /// it, so [`OutputTiming::vrr`](mcsapi_shell::OutputTiming::vrr) is `false` unless set here.
    #[must_use]
    pub fn vrr(mut self, vrr: bool) -> Self {
        self.vrr = vrr;
        self
    }

    /// Declares that the shell shows the menus apps have on the session bus
    /// ([`WindowHint::BusMenu`](mcsapi_shell::WindowHint::BusMenu)). GTK apps
    /// are told, and then draw no menu bar of their own.
    #[must_use]
    pub fn bus_menus(mut self, shown: bool) -> Self {
        self.bus_menus = shown;
        self
    }

    /// Launches an app once the session is up (see [`Command::Launch`](mcsapi_shell::Command::Launch)).
    #[must_use]
    pub fn launch(mut self, app: impl Into<String>) -> Self {
        self.launch.push(app.into());
        self
    }

    /// Starts a runtime client when the session is up, for example a GPUI
    /// panel (see [`RuntimeClient`]).
    #[must_use]
    pub fn runtime(mut self, client: RuntimeClient) -> Self {
        self.runtime.push(client);
        self
    }

    /// Runs a GPUI app inside the compositor, drawn offscreen by
    /// [`smithay_gpui`]: `main` starts it, and its windows reach the shell
    /// through [`Shell::gpui_pictures`].
    #[cfg(feature = "gpui")]
    #[must_use]
    pub fn gpui(mut self, app: impl Into<GpuiApp>) -> Self {
        self.gpui = Some(app.into());
        self
    }

    /// Runs a topmost click-through GPUI overlay app inside the compositor,
    /// drawn above all windows, fullscreen apps, and shell chrome.
    #[cfg(feature = "gpui")]
    #[must_use]
    pub fn enhanced_assistance_overlay(mut self, app: impl Into<GpuiApp>) -> Self {
        self.enhanced_assistance_overlay = Some(app.into());
        self
    }

    /// Sets the physical global hotkey that toggles Enhanced Assistance on or off.
    #[must_use]
    pub fn enhanced_assistance_hotkey(mut self, sym: Keysym, mods: Modifiers) -> Self {
        self.enhanced_assistance_hotkey = Some((sym, mods));
        self
    }

    /// A handle for running jobs on the shell from other threads.
    pub fn remote(&mut self) -> Remote<S> {
        let (sender, channel) = channel::channel();
        self.jobs = Some(channel);
        Remote(sender)
    }

    /// Runs the session until its window closes or the shell quits.
    /// With the `hotpatch` feature in a debug build, this also listens for
    /// patches from `dx serve --hot-patch`; see [`Hot`](crate::Hot).
    /// # Errors
    /// When the display, the socket or the event loop cannot be opened.
    pub fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        hot::connect();
        host::run(self)
    }
}
