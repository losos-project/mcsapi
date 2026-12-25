//! The session's one output, and the nested window that shows it.

use mcsapi_nearest::Nearest as _;
use smithay::{
    backend::winit::WinitEvent,
    output::{Mode as OutputMode, Output, PhysicalProperties, Subpixel},
    reexports::wayland_server::DisplayHandle,
    utils::{Physical, Size, Transform},
};

use super::{Host, backend::Backend};
use mcsapi_shell::Shell;

/// The session's one output, as big as `backend` and refreshing as it does.
pub(super) fn open_output<S: Shell + 'static>(
    dh: &DisplayHandle,
    backend: &Backend,
    refresh_mhz: u32,
) -> Output {
    let model = match backend {
        Backend::Winit(_) => "nested",
        #[cfg(feature = "kms")]
        Backend::Kms(_) => "display",
    };
    let output = Output::new(
        "mcsapi-0".into(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "mcsapi".into(),
            model: model.into(),
        },
    );
    let _global = output.create_global::<Host<S>>(dh);
    let mode = OutputMode {
        size: backend.size(),
        refresh: refresh_mhz.nearest(),
    };
    output.change_current_state(
        Some(mode),
        Some(Transform::Normal),
        None,
        Some((0, 0).into()),
    );
    output.set_preferred(mode);
    output
}

impl<S: Shell + 'static> Host<S> {
    /// The output is now `size`: the window was resized, or on the bare
    /// seat another display became the output.
    pub(super) fn resize_output(&mut self, size: Size<i32, Physical>) {
        let mode = OutputMode {
            size,
            refresh: self.refresh_mhz.nearest(),
        };
        self.output
            .change_current_state(Some(mode), None, None, None);
        self.output.set_preferred(mode);
        self.shell.set_output((size.w, size.h));
    }

    pub(super) fn winit_event(&mut self, event: WinitEvent) {
        // A resize, or the window shown again after being covered; input
        // says itself whether it changes the scene (see `input`).
        if !matches!(event, WinitEvent::Input(_)) {
            self.redraw.dirty = true;
        }
        match event {
            WinitEvent::Resized { size, .. } => self.resize_output(size),
            WinitEvent::Input(event) => self.input(event),
            WinitEvent::CloseRequested => self.signal.stop(),
            #[cfg(feature = "atspi")]
            WinitEvent::Focus(focused) => {
                if let Some(atspi) = &mut self.access.atspi
                    && !atspi.focused(focused)
                {
                    self.access.atspi = None;
                }
            }
            #[cfg(not(feature = "atspi"))]
            WinitEvent::Focus(_) => {}
            WinitEvent::Redraw => {}
        }
        self.run_commands();
    }
}
