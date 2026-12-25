//! Running on the bare seat: DRM/KMS output, libinput input, and seat access
//! through libseat (logind, or seatd).
//!
//! The nested backend draws into a window of another session. This one is
//! for when there is no other session: a display manager's greeter, or a
//! desktop started from a login. It drives every connected display at its
//! preferred mode through GBM buffers, and gives up the GPU and input
//! devices whenever the seat moves to another VT.
//!
//! The first display connected is the session's output: its mode is the
//! size clients and the shell lay out for, and its vblanks pace and time
//! the frames. Every other display shows the same frame, scaled to fit with
//! its aspect kept and the rest black: the displays mirror one another,
//! they do not extend the desktop. A display plugged in later lights up at
//! the next frame, one unplugged goes, and when the output's own display
//! goes, the next one becomes the output and the session takes its size
//! (`rescan`, on udev's change events for the GPU).
//!
//! Frames are triple buffered: one buffer is on screen, one may wait for
//! its page flip, and one more may be queued behind it, which Smithay's
//! surface flips at the vblank that shows the one before. Drawing is paced
//! by a timer at the refresh rate, not by the vblank, so with only one
//! frame allowed past the screen a tick that lands just before the vblank
//! finds the flip still pending and the frame is dropped; on a GPU that
//! takes most of a refresh to draw, every other one is. The cost is a
//! frame of latency when the GPU is ahead, and one more scanout buffer.
//!
//! The frame is drawn exactly as for the nested window, into an offscreen
//! texture, and then copied onto each display's scanout buffer. The chrome and the blur
//! are painted with raw GL, which puts row 0 at the bottom as a window
//! surface does, while a scanout buffer shows row 0 at the top; drawing them
//! straight into it would turn them upside down under the client windows.
//! One extra full-screen copy keeps every layer of the frame identical
//! between the two backends.
//!
//! Clients that draw on the GPU hand over their buffers as dma-bufs
//! (`zwp_linux_dmabuf_v1`), which are only offered here: the nested window
//! has no DRM device to name in the feedback. Where the device can wait on
//! a syncobj through an eventfd, clients may also pass explicit fences
//! (`wp_linux_drm_syncobj_v1`). NVIDIA's EGL Wayland platform needs the
//! first to present at all, and uses the second where it can.
//!
//! The vblank that puts a frame on screen also carries the kernel's
//! timestamp and counter, which `wp_presentation` reports to the clients
//! whose commits the frame showed (see `host::timing`).
//!
//! By default the frame is drawn on the processor, by Mesa's llvmpipe, into
//! dumb buffers the display controller scans out ([`Rendering`]). The GPU's
//! 3D engine is left to a virtual machine that is given the card, and to
//! clients, whose finished pictures it copies to memory for the processor
//! ([`Copier`]). `MCSAPI_RENDERER=gpu` draws the frame on the GPU too.

use std::collections::VecDeque;

use smithay::{
    backend::{
        allocator::{format::FormatSet, gbm::GbmAllocator},
        drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmNode, GbmBufferedSurface},
        libinput::LibinputInputBackend,
        renderer::gles::GlesRenderer,
        session::libseat::{LibSeatSession, LibSeatSessionNotifier},
        udev::UdevBackend,
    },
    desktop::utils::OutputPresentationFeedback,
    reexports::{
        drm::control::{Mode, connector, crtc},
        input::Libinput,
    },
    utils::{Physical, Size},
};

use crate::{Renderer as Rendering, host::held::Held};
pub(crate) use copier::Copier;

mod connected;
mod copier;
mod displays;
mod gamma;
mod gpu;
mod mesa;
mod open;
mod present;
mod seat;
mod vblank;

/// Frames past the one on screen: one waiting for its flip and one queued
/// behind it, which is triple buffering. Smithay's surface holds no more.
const QUEUED_FRAMES: usize = 2;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The GPU, displays and seat of a session on the bare seat.
pub(crate) struct Kms {
    pub(crate) session: LibSeatSession,
    pub(crate) drm: DrmDevice,
    pub(crate) renderer: GlesRenderer,
    /// What `renderer` is: software, unless the GPU was asked for or
    /// software was not to be had.
    rendering: Rendering,
    /// Brings what clients draw on the GPU to a `renderer` that is not one.
    pub(crate) copier: Option<Copier>,
    pub(crate) libinput: Libinput,
    /// The node clients should allocate their buffers on: the GPU's render
    /// node, else (a display-only device) the node this session opened.
    node: DrmNode,
    /// What a display plugged in later gets its scanout buffers from.
    allocator: GbmAllocator<DrmDeviceFd>,
    formats: FormatSet,
    /// The displays driven, the output's first (see the module's note).
    displays: Vec<Display>,
    /// The output's size and refresh rate, kept while no display is
    /// connected, which draws nothing until one is.
    size: Size<i32, Physical>,
    refresh_mhz: u32,
    /// Client surfaces drawn into the frame being drawn. Each holds its
    /// client's buffer, and Smithay releases a buffer (`wl_buffer.release`,
    /// and the syncobj release point) as soon as nothing holds it, which is
    /// when the CPU is done with it, not the GPU. They move to the output's
    /// `queued` with their frame, and are let go at the vblank that puts it
    /// on screen: its scanout buffer waited on a fence put after the
    /// sampling on the same context, so the GPU is done with them then. The
    /// other displays copy the finished frame, not the clients' buffers.
    /// Without this a client could draw into a buffer the GPU still reads:
    /// harmless where the kernel orders the two through the dma-buf's
    /// implicit fences, torn frames where nothing does.
    pub(crate) in_flight: Held,
    /// Whether this session holds the seat (it is on the active VT).
    pub(crate) active: bool,
    /// Whether the displays are on: `zwlr_output_power_v1` turns them off.
    powered: bool,
}

/// One display: its connector, the CRTC scanning out to it at its mode, and
/// the surface its frames go through.
struct Display {
    connector: connector::Handle,
    crtc: crtc::Handle,
    mode: Mode,
    surface: GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>,
    /// The frames handed to the surface whose vblank has not come yet,
    /// oldest first. The first waits for its page flip, a second for the
    /// vblank that shows the first.
    queued: VecDeque<Queued>,
    /// The gamma ramp a `zwlr_gamma_control_v1` client replaced, to put
    /// back when it lets go: red, then green, then blue.
    replaced_gamma: Option<Vec<u16>>,
}

/// A frame handed to a display's surface: the client surfaces it drew, and
/// their presentation feedback, on the output's display only. Dropping it
/// discards the feedback.
struct Queued {
    elements: Held,
    feedback: Option<OutputPresentationFeedback>,
}

/// Event sources the host puts on its loop.
pub(crate) struct Sources {
    pub(crate) session: LibSeatSessionNotifier,
    pub(crate) drm: DrmDeviceNotifier,
    pub(crate) input: LibinputInputBackend,
    /// Displays plugged in and out: the GPU's change events.
    pub(crate) udev: UdevBackend,
}

impl Kms {
    /// The output's size in pixels.
    pub(crate) fn size(&self) -> Size<i32, Physical> {
        self.size
    }

    /// The output's refresh rate in millihertz.
    pub(crate) fn refresh_mhz(&self) -> u32 {
        self.refresh_mhz
    }

    /// Whether a frame may be drawn now: the seat is ours and the output's
    /// surface can take another frame (see the module's note on triple
    /// buffering). The other displays take it if they can.
    pub(crate) fn can_draw(&self) -> bool {
        self.active
            && self.powered
            && self
                .displays
                .first()
                .is_some_and(|d| d.queued.len() < QUEUED_FRAMES)
    }
}

/// Whether to run on the bare seat: `MCSAPI_BACKEND=kms` or `=winit` decides;
/// otherwise when there is no Wayland or X11 session to nest in.
pub(crate) fn wanted() -> bool {
    match std::env::var("MCSAPI_BACKEND").as_deref() {
        Ok("kms" | "drm") => true,
        Ok(_) => false,
        Err(_) => {
            std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none()
        }
    }
}
