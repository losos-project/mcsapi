//! Which GPU drives the displays, and what clients may use it for.

use std::{io, path::PathBuf};

use smithay::{
    backend::{drm::DrmDeviceFd, renderer::ImportDma, udev},
    wayland::{
        dmabuf::{DmabufFeedback, DmabufFeedbackBuilder},
        drm_syncobj::supports_syncobj_eventfd,
    },
};

use super::{Kms, Result};
use crate::Renderer as Rendering;

/// The GPU to drive the display with: `MCSAPI_DRM_DEVICE` (a path such as
/// `/dev/dri/card1`) when set, else the seat's primary GPU, else its first
/// GPU on a bus.
///
/// The primary GPU is the one the firmware showed its screen on. Once a
/// virtual machine is given that card (VFIO), it has no DRM device here and
/// the display moves to another GPU, typically the one built into the CPU.
/// The firmware's framebuffer (`simpledrm`) may still be listed for it
/// then, a platform device with no bus of its own, and is passed over for
/// any real GPU: it shows nothing once the card is gone.
pub(super) fn gpu(seat: &str) -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("MCSAPI_DRM_DEVICE") {
        return Ok(path.into());
    }
    if let Some(path) = udev::primary_gpu(seat)? {
        return Ok(path);
    }
    let gpus = udev::all_gpus(seat)?;
    gpus.iter()
        .find(|path| on_a_bus(path))
        .or_else(|| gpus.first())
        .cloned()
        .ok_or_else(|| format!("no GPU on seat {seat}").into())
}

/// Whether the DRM device at `path` (`/dev/dri/cardN`) hangs off PCI or
/// another bus, rather than being the firmware's framebuffer, which sits
/// under `/sys/devices/platform`.
fn on_a_bus(path: &std::path::Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let device = std::path::Path::new("/sys/class/drm")
        .join(name)
        .join("device");
    std::fs::canonicalize(device).is_ok_and(|real| !real.starts_with("/sys/devices/platform"))
}

impl Kms {
    /// The device clients are told to draw dma-bufs on, as a `dev_t`; none
    /// in software, where they draw into shared memory.
    pub(crate) fn client_device(&self) -> Option<u64> {
        (self.rendering == Rendering::Gpu).then(|| self.node.dev_id())
    }

    /// The `zwp_linux_dmabuf_v1` feedback for every surface: the buffers
    /// this renderer can sample from, allocated on the GPU's render node.
    /// Every client surface is composited into the offscreen frame, none
    /// is scanned out directly, so there is no scanout tranche to offer.
    pub(crate) fn dmabuf_feedback(&self) -> io::Result<DmabufFeedback> {
        if self.rendering == Rendering::Software {
            // A client on the GPU would draw dma-bufs the processor then
            // reads back, slower than the copy into shared memory a client
            // makes when there is no dma-buf global.
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "software rendering: clients draw into shared memory",
            ));
        }
        DmabufFeedbackBuilder::new(self.node.dev_id(), self.renderer.dmabuf_formats()).build()
    }

    /// The device to import clients' syncobj timelines on, when it can
    /// signal a timeline point through an eventfd: without that a commit
    /// cannot wait for its acquire point, so explicit sync is not offered.
    /// It needs kernel 6.6 or newer and a driver with timeline syncobjs;
    /// virtio-gpu and the software drivers may lack them.
    pub(crate) fn syncobj_device(&self) -> Option<DrmDeviceFd> {
        let fd = self.drm.device_fd();
        supports_syncobj_eventfd(fd).then(|| fd.clone())
    }
}
