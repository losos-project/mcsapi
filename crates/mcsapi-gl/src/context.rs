//! A renderer's GL functions, and the proof that its context is current.

use std::{
    ffi::CStr,
    marker::PhantomData,
    sync::atomic::{AtomicU64, Ordering},
};

use smithay::backend::{
    egl::{self, EGLContext},
    renderer::{
        ContextId, Frame as _, Renderer as _,
        gles::{GlesError, GlesFrame, GlesRenderer, GlesTexture, ffi},
    },
};

use crate::Error;

/// Which [`Gl`] an object was made with. Each number is given out once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Owner(u64);

impl Owner {
    fn next() -> Self {
        static LAST: AtomicU64 = AtomicU64::new(0);
        Self(LAST.fetch_add(1, Ordering::Relaxed))
    }
}

/// The GL functions of one renderer's context.
pub struct Gl {
    functions: glow::Context,
    renderer: ContextId<GlesTexture>,
    owner: Owner,
    renderer_name: String,
}

impl Gl {
    /// Loads the functions of `renderer`'s context, which becomes current.
    /// # Errors
    /// When the context cannot be made current.
    pub fn load(renderer: &mut GlesRenderer) -> Result<Self, GlesError> {
        let renderer_name = renderer_name(renderer)?;
        let functions = renderer.with_context(|_| {
            // SAFETY: `with_context` made the renderer's context current, and
            // EGL gives the functions, which every context of it may call.
            unsafe { glow::Context::from_loader_function(|name| egl::get_proc_address(name)) }
        })?;
        Ok(Self {
            functions,
            renderer: renderer.context_id(),
            owner: Owner::next(),
            renderer_name,
        })
    }

    /// What GL calls the thing that draws, as it said when it was loaded.
    #[must_use]
    pub fn renderer_name(&self) -> &str {
        &self.renderer_name
    }

    /// Makes `renderer`'s context current, between two frames.
    /// # Errors
    /// When that fails, or `renderer` is not the one this was loaded from.
    pub fn outside_frame<'a>(
        &'a self,
        renderer: &'a mut GlesRenderer,
    ) -> Result<Current<'a>, Error> {
        renderer.with_context(|_| ())?;
        self.current(&renderer.context_id(), renderer.egl_context())
    }

    /// Calls GL in the middle of `frame`, whose target stays bound.
    /// # Errors
    /// When `frame` is of another renderer, or its context is not current.
    pub fn in_frame<'a>(&'a self, frame: &'a mut GlesFrame<'_, '_>) -> Result<Current<'a>, Error> {
        self.current(&frame.context_id(), frame.egl_context())
    }

    fn current<'a>(
        &'a self,
        renderer: &ContextId<GlesTexture>,
        egl: &'a EGLContext,
    ) -> Result<Current<'a>, Error> {
        if *renderer != self.renderer {
            return Err(Error::AnotherRenderer);
        }
        let current = Current {
            gl: self,
            egl,
            _thread: PhantomData,
        };
        current.gl().map(|_| ())?;
        Ok(current)
    }
}

/// What GL calls the thing that draws for `renderer`, such as `llvmpipe`. It
/// is empty where GL does not say.
/// # Errors
/// When the renderer's context cannot be made current.
pub fn renderer_name(renderer: &mut GlesRenderer) -> Result<String, GlesError> {
    renderer.with_context(|gl| {
        // SAFETY: the context is current, and GetString returns null or a
        // string that ends in a zero and that the driver keeps.
        let name = unsafe {
            let name = gl.GetString(ffi::RENDERER);
            (!name.is_null()).then(|| CStr::from_ptr(name.cast()))
        };
        name.map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    })
}

/// A renderer's context while it is the current one of this thread. It holds
/// the renderer or its frame, so neither draws in between, and it cannot go
/// to another thread. Another renderer may still become current meanwhile,
/// so each call asks EGL again, which reads one variable of the thread.
pub struct Current<'a> {
    gl: &'a Gl,
    egl: &'a EGLContext,
    /// Neither `Send` nor `Sync`.
    _thread: PhantomData<*const ()>,
}

impl Current<'_> {
    /// The functions, if their context is current now.
    pub(crate) fn gl(&self) -> Result<&glow::Context, Error> {
        if self.egl.is_current() {
            Ok(&self.gl.functions)
        } else {
            Err(Error::NotCurrent)
        }
    }

    /// Whose the objects made here are.
    pub(crate) fn owner(&self) -> Owner {
        self.gl.owner
    }

    /// The functions, for an object of `owner`.
    pub(crate) fn gl_for(&self, owner: Owner) -> Result<&glow::Context, Error> {
        if owner == self.owner() {
            self.gl()
        } else {
            Err(Error::AnotherContext)
        }
    }

    /// What GL calls the thing that draws, as it said when it was loaded.
    #[must_use]
    pub fn renderer_name(&self) -> &str {
        self.gl.renderer_name()
    }
}
