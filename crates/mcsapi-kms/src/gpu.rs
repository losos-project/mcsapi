//! Which GPU drives the displays, and what clients may use it for.

use std::{io, path::PathBuf};

use smithay::{
    backend::{allocator::dmabuf::Dmabuf, drm::DrmDeviceFd, renderer::ImportDma, udev},
    wayland::{
        dmabuf::{DmabufFeedback, DmabufFeedbackBuilder},
        drm_syncobj::supports_syncobj_eventfd,
    },
};

use super::{Kms, Result};
use mcsapi_scene::Renderer as Rendering;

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
    /// What draws the frame.
    #[must_use]
    pub fn rendering(&self) -> Rendering {
        self.rendering
    }

    /// The device captures of the screen are drawn into dma-bufs on, as a
    /// `dev_t`; none in software, whose captures go into shared memory.
    #[must_use]
    pub fn capture_device(&self) -> Option<u64> {
        (self.rendering != Rendering::Software).then(|| self.node.dev_id())
    }

    /// The `zwp_linux_dmabuf_v1` feedback for every surface: the buffers
    /// this renderer can sample from, or the GPU can copy for it where it is
    /// the processor. None is scanned out directly, so there is no scanout tranche.
    /// # Errors
    /// When there is no GPU to draw on, or the table of formats cannot be made.
    pub fn dmabuf_feedback(&self) -> io::Result<DmabufFeedback> {
        let formats = match (self.rendering, &self.copier) {
            (Rendering::Both | Rendering::Gpu, _) => self.renderer.dmabuf_formats(),
            (Rendering::Software, Some(copier)) => copier.formats(),
            (Rendering::Software, None) => {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "no GPU to draw on: clients draw into shared memory",
                ));
            }
        };
        DmabufFeedbackBuilder::new(self.node.dev_id(), formats).build()
    }

    /// Whether a buffer a client just made can be drawn. The renderer keeps
    /// what it imports for when it is.
    /// # Errors
    /// When neither the renderer nor the copier can import it.
    pub fn check_dmabuf(&mut self, buffer: &Dmabuf) -> Result {
        match &mut self.copier {
            Some(copier) => copier.check(buffer),
            None => Ok(self.renderer.import_dmabuf(buffer, None).map(drop)?),
        }
    }

    /// The device to import clients' syncobj timelines on, when it can
    /// signal a timeline point through an eventfd: without that a commit
    /// cannot wait for its acquire point, so explicit sync is not offered.
    /// It needs kernel 6.6 or newer and a driver with timeline syncobjs;
    /// virtio-gpu and the software drivers may lack them.
    #[must_use]
    pub fn syncobj_device(&self) -> Option<DrmDeviceFd> {
        let fd = self.drm.device_fd();
        supports_syncobj_eventfd(fd).then(|| fd.clone())
    }
}
