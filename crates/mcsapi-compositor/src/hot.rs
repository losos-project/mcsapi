//! Hot-patching a shell while its nested session keeps running.

use std::ops::{Deref, DerefMut};

#[cfg(test)]
mod tests;

/// Calls a shell method through Subsecond's jump table when the `hotpatch`
/// feature is on, so the newest patched version runs. Release builds and
/// builds without the feature call it directly.
macro_rules! hot {
    ($method:path, $($arg:expr),+ $(,)?) => {{
        #[cfg(feature = "hotpatch")]
        {
            subsecond::HotFn::current($method).call(($($arg,)+))
        }
        #[cfg(not(feature = "hotpatch"))]
        {
            $method($($arg),+)
        }
    }};
}

// After the macro, which it calls.
mod shell;

/// A [`Shell`](mcsapi_shell::Shell) whose methods are hot-patched in debug builds.
///
/// Wrap the shell with it and run the binary under `dx serve --hot-patch`
/// with the `hotpatch` feature: editing a `Shell` method in the binary's own
/// crate (an example or `main.rs`) swaps in the new code on save, while the
/// nested window, its Wayland clients and the shell's state stay alive.
/// Changes to a struct's fields, or to other crates, still need a restart.
///
/// Without the feature, or in release builds, every call goes straight to
/// the inner shell.
///
/// ```no_run
/// # use mcsapi::WindowId;
/// # use mcsapi_compositor::{Compositor, Hot, Placement, Shell};
/// # struct Tiling;
/// # impl Shell for Tiling {
/// #     fn map_window(&mut self, _: &str, _: &str) -> WindowId { WindowId::new(1).unwrap() }
/// #     fn unmap_window(&mut self, _: WindowId) {}
/// #     fn set_output(&mut self, _: (i32, i32)) {}
/// #     fn focused(&self) -> Option<WindowId> { None }
/// #     fn placements(&self) -> Vec<Placement> { Vec::new() }
/// # }
/// Compositor::new(Hot(Tiling)).run()?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Hot<S>(pub S);

impl<S> Deref for Hot<S> {
    type Target = S;

    fn deref(&self) -> &S {
        &self.0
    }
}

impl<S> DerefMut for Hot<S> {
    fn deref_mut(&mut self) -> &mut S {
        &mut self.0
    }
}

/// Starts receiving patches from `dx serve` (a no-op when not launched by it).
#[cfg(feature = "hotpatch")]
pub(crate) fn connect() {
    if cfg!(debug_assertions) {
        dioxus_devtools::connect_subsecond();
    }
}

#[cfg(not(feature = "hotpatch"))]
pub(crate) fn connect() {}
