//! Taking the seat, the GPU and the input devices.

use smithay::{
    backend::{
        allocator::gbm::{GbmAllocator, GbmBufferFlags},
        drm::{DrmDevice, DrmDeviceFd, DrmNode, NodeType},
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        session::{Session, libseat::LibSeatSession},
        udev::UdevBackend,
    },
    reexports::{input::Libinput, rustix::fs::OFlags},
    utils::DeviceFd,
};
use tracing::{info, warn};

use super::{
    Copier, Kms, Result, Sources,
    gpu::gpu,
    mesa::{open_gl, renderer_name},
};
use mcsapi_scene::{Renderer as Rendering, held::Held};
use mcsapi_shell::DisplayLayout;

impl Kms {
    /// Takes the seat, the GPU and its connected displays, drawing the way
    /// [`Rendering`] says, or as [`Rendering::otherwise`] does.
    /// # Errors
    /// When any of them cannot be taken, or no display is connected.
    pub fn open(requested: Option<Rendering>) -> Result<(Self, Sources)> {
        let from_env = Rendering::from_env();
        if requested.is_none()
            && from_env.is_none()
            && let Some(value) = std::env::var_os("MCSAPI_RENDERER").filter(|v| !v.is_empty())
        {
            warn!(
                ?value,
                "MCSAPI_RENDERER is none of `both`, `software` and `gpu`"
            );
        }
        let mut wanted = requested.or(from_env).unwrap_or_default();
        loop {
            // A Mesa without llvmpipe, a card that only shows pictures, or
            // one whose scanout will not take what it draws.
            match (Self::open_with(wanted), wanted.otherwise()) {
                (Err(e), Some(next)) => {
                    warn!(error = %e, ?wanted, ?next, "cannot draw the desktop this way");
                    wanted = next;
                }
                (opened, _) => return opened,
            }
        }
    }

    fn open_with(rendering: Rendering) -> Result<(Self, Sources)> {
        let (mut session, session_notifier) = LibSeatSession::new()
            .map_err(|e| format!("cannot take the seat (is this a logind session?): {e}"))?;
        let seat = session.seat();

        let path = gpu(&seat)?;
        let fd = session
            .open(
                &path,
                OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
            )
            .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
        let fd = DrmDeviceFd::new(DeviceFd::from(fd));
        let node = DrmNode::from_file(&fd)?;
        let node = node
            .node_with_type(NodeType::Render)
            .and_then(std::result::Result::ok)
            .unwrap_or(node);
        let (drm, drm_notifier) = DrmDevice::new(fd.clone(), true)?;
        let (gbm, mut renderer, formats) = open_gl(&fd, rendering)?;
        let name = renderer_name(&mut renderer);
        let software = mcsapi_scene::rasterizer::is_software(&name);
        match rendering {
            Rendering::Both if software => {
                return Err(format!("the card draws on the processor ({name})").into());
            }
            Rendering::Software if !software => {
                warn!(renderer = %name, "Mesa drew on a GPU although software was asked for");
            }
            _ => {}
        }
        info!(renderer = %name, ?rendering, "drawing");
        let copier = match rendering {
            Rendering::Both | Rendering::Gpu => None,
            Rendering::Software => Copier::open(node)
                .inspect_err(|e| info!(reason = %e, "clients draw on the processor too"))
                .ok(),
        };
        let allocator = GbmAllocator::new(gbm, GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);

        let mut libinput = Libinput::new_with_udev(LibinputSessionInterface::from(session.clone()));
        libinput
            .udev_assign_seat(&seat)
            .map_err(|()| format!("libinput cannot use seat {seat}"))?;
        let input = LibinputInputBackend::new(libinput.clone());
        let udev = UdevBackend::new(&seat)?;

        let active = session.is_active();
        let mut kms = Self {
            session,
            drm,
            renderer,
            rendering,
            copier,
            libinput,
            node,
            allocator,
            formats,
            displays: Vec::new(),
            layout: DisplayLayout::default(),
            arranged: Vec::new(),
            frames: 0,
            size: (0, 0).into(),
            refresh_mhz: 60_000,
            in_flight: Held::default(),
            active,
            powered: true,
        };
        kms.rescan();
        if kms.displays.is_empty() {
            return Err("no connected display".into());
        }
        Ok((
            kms,
            Sources {
                session: session_notifier,
                drm: drm_notifier,
                input,
                udev,
            },
        ))
    }
}

/// Whether to run on the bare seat: `MCSAPI_BACKEND=kms` or `=winit` decides;
/// otherwise when there is no Wayland or X11 session to nest in.
#[must_use]
pub fn wanted() -> bool {
    match std::env::var("MCSAPI_BACKEND").as_deref() {
        Ok("kms" | "drm") => true,
        Ok(_) => false,
        Err(_) => {
            std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none()
        }
    }
}
