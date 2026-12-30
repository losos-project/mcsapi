//! What draws the frame.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// What draws the frame on the bare seat (the nested window draws with
/// whatever GL its parent session gives).
///
/// Software is the default: the processor draws with Mesa's llvmpipe, and
/// the GPU only scans out what it drew, so its 3D engine stays free for a
/// virtual machine, a game or an idle clock. Clients draw on the GPU either
/// way, where there is one.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Renderer {
    /// Mesa's llvmpipe, on the processor.
    #[default]
    Software,
    /// The GPU's own driver.
    Gpu,
}

impl Renderer {
    /// What `MCSAPI_RENDERER` says: `gpu` (or `hardware`, `hw`), or
    /// `software` (or `cpu`, `llvmpipe`); `None` when it is not set or says
    /// neither.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        Self::parse(std::env::var("MCSAPI_RENDERER").ok().as_deref())
    }

    fn parse(value: Option<&str>) -> Option<Self> {
        match value?.trim() {
            "software" | "cpu" | "llvmpipe" => Some(Self::Software),
            "gpu" | "hardware" | "hw" => Some(Self::Gpu),
            _ => None,
        }
    }

    /// What tells OpenGL and Vulkan in a program to draw this way: nothing
    /// for the GPU, which they find by themselves.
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
            .filter(move |_| self == Self::Software)
            .filter_map(|(name, value)| Some((name, value?)))
    }

    /// Runs `load`, which loads drivers into this process, so that they draw
    /// this way. The variables are put back after it: programs started later
    /// and the GPU's copier in `mcsapi-kms` choose their own drivers.
    ///
    /// # Safety
    ///
    /// No other thread may read the environment through C while this runs.
    pub unsafe fn loading<T>(self, load: impl FnOnce() -> T) -> T {
        if self == Self::Gpu {
            return load();
        }
        // The first gives GBM buffers in memory, which a display can show.
        // NVIDIA's drivers stay in EGL's list, which it reads only once.
        let software = [
            ("GBM_ALWAYS_SOFTWARE", "1"),
            ("LIBGL_ALWAYS_SOFTWARE", "1"),
            ("VK_LOADER_DRIVERS_SELECT", "lvp_icd*"),
        ];
        let before = software.map(|(name, _)| (name, std::env::var_os(name)));
        for (name, value) in software {
            // SAFETY: the caller keeps other threads from reading it.
            unsafe { std::env::set_var(name, value) };
        }
        let loaded = load();
        for (name, value) in before {
            // SAFETY: as above.
            unsafe {
                match value {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
        loaded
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
mod tests {
    use super::*;

    #[test]
    fn the_renderer_is_named_by_its_variable_and_software_is_the_default() {
        assert_eq!(Renderer::default(), Renderer::Software);
        assert_eq!(Renderer::parse(None), None);
        assert_eq!(Renderer::parse(Some("")), None);
        assert_eq!(Renderer::parse(Some("cpu")), Some(Renderer::Software));
        assert_eq!(Renderer::parse(Some("llvmpipe")), Some(Renderer::Software));
        assert_eq!(Renderer::parse(Some("gpu")), Some(Renderer::Gpu));
        assert_eq!(Renderer::parse(Some(" hardware\n")), Some(Renderer::Gpu));
        assert_eq!(Renderer::parse(Some("vulkan")), None);
    }

    #[test]
    fn only_software_changes_what_a_program_draws_with() {
        assert_eq!(Renderer::Gpu.environment().count(), 0);
        let software: Vec<_> = Renderer::Software.environment().collect();
        assert!(software.contains(&("LIBGL_ALWAYS_SOFTWARE", "1".into())));
        assert!(software.contains(&("VK_LOADER_DRIVERS_SELECT", "lvp_icd*".into())));
    }

    #[test]
    fn the_variables_are_put_back_after_loading() {
        let select = || std::env::var("VK_LOADER_DRIVERS_SELECT").ok();
        let before = select();
        // SAFETY: no other test reads the environment through C.
        assert_eq!(unsafe { Renderer::Gpu.loading(select) }, before);
        // SAFETY: as above.
        let during = unsafe { Renderer::Software.loading(select) };
        assert_eq!(during.as_deref(), Some("lvp_icd*"));
        assert_eq!(select(), before);
    }
}
