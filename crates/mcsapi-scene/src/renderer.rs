//! What draws the frame.

/// What draws the frame on the bare seat (the nested window draws with
/// whatever GL its parent session gives).
///
/// Software is the default: the processor draws with Mesa's llvmpipe, and
/// the GPU only scans out what it drew, so its 3D engine stays free for a
/// virtual machine, a game or an idle clock. Clients then draw into shared
/// memory, as no dma-bufs are offered.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Renderer {
    /// Mesa's llvmpipe, on the processor.
    #[default]
    Software,
    /// The GPU's own driver, and clients' dma-bufs.
    Gpu,
}

impl Renderer {
    /// What `MCSAPI_RENDERER` says: `gpu` (or `hardware`, `hw`), or
    /// `software` (or `cpu`, `llvmpipe`); `None` when it is not set or says
    /// neither.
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
}
