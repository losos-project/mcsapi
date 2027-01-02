//! Where frames go and input comes from.

use smithay::{
    backend::{
        renderer::gles::GlesRenderer,
        winit::{self, WinitEventLoop, WinitGraphicsBackend},
    },
    reexports::winit::{dpi::LogicalSize, window::Window as WinitWindow},
    utils::{Physical, Size},
};

use super::Result;
use mcsapi_scene::Renderer;

/// Where frames go and input comes from.
pub(super) enum Backend {
    /// A window of another Wayland or X11 session.
    Winit(Box<WinitGraphicsBackend<GlesRenderer>>),
    /// The bare seat: DRM/KMS, libinput and libseat.
    #[cfg(feature = "kms")]
    Kms(Box<mcsapi_kms::Kms>),
}

impl Backend {
    pub(super) fn size(&self) -> Size<i32, Physical> {
        match self {
            Self::Winit(b) => b.window_size(),
            #[cfg(feature = "kms")]
            Self::Kms(k) => k.size(),
        }
    }

    pub(super) fn renderer(&mut self) -> &mut GlesRenderer {
        match self {
            Self::Winit(b) => b.renderer(),
            #[cfg(feature = "kms")]
            Self::Kms(k) => &mut k.renderer,
        }
    }

    /// The device captures of the screen are drawn into buffers on, as a
    /// `dev_t`. Only the bare seat says: a nested session's GPU is its
    /// parent's business.
    pub(super) fn capture_device(&self) -> Option<u64> {
        match self {
            Self::Winit(_) => None,
            #[cfg(feature = "kms")]
            Self::Kms(k) => k.capture_device(),
        }
    }

    /// The refresh rate to start with, in thousandths of a hertz. A window's
    /// is not known until its first frame.
    pub(super) fn first_refresh_mhz(&self) -> u32 {
        match self {
            Self::Winit(_) => 60_000,
            #[cfg(feature = "kms")]
            Self::Kms(k) => k.refresh_mhz(),
        }
    }

    /// What draws the desktop's own pictures. In a window, whose frame is
    /// drawn as the parent session wants, `MCSAPI_RENDERER` decides, and the
    /// rest is the processor's without it.
    pub(super) fn rendering(&self) -> Renderer {
        match self {
            Self::Winit(_) => Renderer::from_env().unwrap_or(Renderer::Software),
            #[cfg(feature = "kms")]
            Self::Kms(k) => k.rendering(),
        }
    }

    /// Loads the driver GPUI's windows are drawn with, before the first of
    /// them would: that one takes the GPU where there is one.
    #[cfg(feature = "gpui")]
    pub(super) fn load_gpui_driver(&self) {
        let load = smithay_gpui::Runtime::load_driver;
        let loaded = self.rendering().loading(load);
        if let Err(e) = loaded.map_err(Into::into).and_then(|loaded| loaded) {
            tracing::warn!(error = %e, "no driver draws the desktop's windows");
        }
    }

    /// The refresh rate of the monitor showing the session window, checked
    /// again each time (the window can move between monitors), or of the bare
    /// seat's output.
    pub(super) fn monitor_refresh(&self) -> u32 {
        match self {
            Self::Winit(b) => b
                .window()
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz())
                .filter(|&r| r >= 1_000)
                .unwrap_or(60_000),
            #[cfg(feature = "kms")]
            Self::Kms(k) => k.refresh_mhz(),
        }
    }

    /// Whether a frame may be drawn now: on the bare seat, only while the
    /// seat is ours and fewer than two frames wait for the screen.
    pub(super) fn can_draw(&self) -> bool {
        match self {
            Self::Winit(_) => true,
            #[cfg(feature = "kms")]
            Self::Kms(k) => k.can_draw(),
        }
    }

    /// Whether the frame is drawn into an offscreen texture and copied to the
    /// screen afterwards (see `kms.rs`). Always on the bare seat; in a window
    /// only with `MCSAPI_OFFSCREEN=1`, which exercises the same path where it
    /// can be looked at.
    pub(super) fn offscreen(&self) -> bool {
        match self {
            Self::Winit(_) => std::env::var_os("MCSAPI_OFFSCREEN").is_some_and(|v| v == "1"),
            #[cfg(feature = "kms")]
            Self::Kms(_) => true,
        }
    }
}

/// A backend, and where its events come from.
pub(super) struct Opened {
    pub(super) backend: Backend,
    /// The nested window's events.
    pub(super) window: Option<WinitEventLoop>,
    /// The bare seat's.
    #[cfg(feature = "kms")]
    pub(super) seat: Option<mcsapi_kms::Sources>,
}

impl Opened {
    /// The bare seat where it is wanted, else a window of the session this
    /// one runs in.
    pub(super) fn open(
        title: String,
        (w, h): (i32, i32),
        #[cfg(feature = "kms")] renderer: Option<Renderer>,
    ) -> Result<Self> {
        #[cfg(feature = "kms")]
        if mcsapi_kms::wanted() {
            let (kms, sources) = mcsapi_kms::Kms::open(renderer)?;
            return Ok(Self {
                backend: Backend::Kms(Box::new(kms)),
                window: None,
                seat: Some(sources),
            });
        }
        let (backend, events) = winit::init_from_attributes::<GlesRenderer>(
            WinitWindow::default_attributes()
                .with_title(title)
                .with_inner_size(LogicalSize::new(w, h))
                .with_visible(true),
        )
        .map_err(|e| format!("cannot open a window for the session: {e}"))?;
        Ok(Self {
            backend: Backend::Winit(Box::new(backend)),
            window: Some(events),
            #[cfg(feature = "kms")]
            seat: None,
        })
    }
}
