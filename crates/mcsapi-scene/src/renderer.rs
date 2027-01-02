//! What draws the frame.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use mcsapi_gl::NotSafeHere;

/// What draws the frame on the bare seat (the nested window draws with
/// whatever GL its parent session gives).
///
/// Both is the default, each doing what it does best (see
/// [`crate::shares`]). Where the GPU cannot draw, the processor draws all of
/// it. Clients draw on the GPU either way, where there is one.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Renderer {
    /// The processor and the GPU, each for about half of the time it takes.
    #[default]
    Both,
    /// Mesa's llvmpipe, on the processor. The GPU only scans out what it
    /// drew.
    Software,
    /// The GPU's own driver.
    Gpu,
}

impl Renderer {
    /// What to draw with where this one cannot be had, if there is anything.
    #[must_use]
    pub fn otherwise(self) -> Option<Self> {
        match self {
            Self::Both => Some(Self::Software),
            // A Mesa without llvmpipe.
            Self::Software => Some(Self::Gpu),
            Self::Gpu => None,
        }
    }

    /// What `MCSAPI_RENDERER` says: `both`, `gpu` (or `hardware`, `hw`), or
    /// `software` (or `cpu`, `llvmpipe`); `None` when it is not set or says
    /// neither.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        Self::parse(std::env::var("MCSAPI_RENDERER").ok().as_deref())
    }

    fn parse(value: Option<&str>) -> Option<Self> {
        match value?.trim() {
            "both" | "shared" => Some(Self::Both),
            "software" | "cpu" | "llvmpipe" => Some(Self::Software),
            "gpu" | "hardware" | "hw" => Some(Self::Gpu),
            _ => None,
        }
    }

    /// What tells OpenGL and Vulkan in a part of the desktop to draw this
    /// way: nothing for the GPU, which they find by themselves. Text and
    /// widgets are the processor's where both draw.
    pub fn environment(self) -> impl Iterator<Item = (&'static str, OsString)> {
        let mesa = Self::mesa().map(PathBuf::into_os_string);
        let software = [
            ("LIBGL_ALWAYS_SOFTWARE", Some("1".into())),
            // Vulkan's loader takes no other driver than Mesa's lavapipe.
            ("VK_LOADER_DRIVERS_SELECT", Some("lvp_icd*".into())),
            // NVIDIA's OpenGL heeds none of Mesa's variables.
            ("__GLX_VENDOR_LIBRARY_NAME", Some("mesa".into())),
            ("__EGL_VENDOR_LIBRARY_FILENAMES", mesa),
        ];
        software
            .into_iter()
            .filter(move |_| self != Self::Gpu)
            .filter_map(|(name, value)| Some((name, value?)))
    }

    /// Runs `load`, which loads drivers for text and widgets into this
    /// process, so that they draw this way. Programs started later and the
    /// GPU's copier in `mcsapi-kms` choose their own drivers.
    ///
    /// # Errors
    ///
    /// When the environment cannot say so here ([`mcsapi_gl::in_software`]).
    pub fn loading<T>(self, load: impl FnOnce() -> T) -> Result<T, NotSafeHere> {
        match self {
            Self::Gpu => Ok(load()),
            Self::Both | Self::Software => mcsapi_gl::in_software(load),
        }
    }

    /// Mesa's entry in the lists that EGL finds its drivers by.
    fn mesa() -> Option<PathBuf> {
        ["/run/opengl-driver/share", "/etc", "/usr/share"]
            .map(|folder| Path::new(folder).join("glvnd/egl_vendor.d/50_mesa.json"))
            .into_iter()
            .find(|file| file.exists())
    }
}

#[cfg(test)]
mod tests;
