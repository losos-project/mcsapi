//! The `wl_output` of each display: made when it shows a part of the screen
//! of its own, kept like it, and taken away with it.

use mcsapi::Geometry;
use mcsapi_nearest::Nearest as _;
use smithay::{
    output::{Mode as OutputMode, Output, PhysicalProperties, Subpixel},
    utils::Transform,
};

use super::{super::Host, Other};
use mcsapi_shell::{Display, Shell};

impl DisplayOutput for Output {}

/// Keeping a `wl_output` like its display.
trait DisplayOutput {
    /// An output for a display, named after its connector.
    fn of_display(display: &Display) -> Output {
        let words = |said: &str| if said.is_empty() { "Unknown" } else { said }.to_owned();
        Output::new(
            display.connector().to_owned(),
            PhysicalProperties {
                size: (0, 0).into(),
                subpixel: Subpixel::Unknown,
                make: words(display.identity().make()),
                model: words(display.identity().model()),
            },
        )
    }

    /// Says where `output` is, and its mode: the size of its part of the
    /// screen, which mirrored is the main display's.
    fn show(output: &Output, area: Geometry, refresh_mhz: u32) {
        let mode = OutputMode {
            size: (area.size.w, area.size.h).into(),
            refresh: refresh_mhz.nearest(),
        };
        let before = output.current_mode();
        if before != Some(mode) || output.current_location() != area.loc {
            let turned = Some(Transform::Normal);
            output.change_current_state(Some(mode), turned, None, Some(area.loc));
            output.set_preferred(mode);
            if let Some(before) = before.filter(|before| *before != mode) {
                output.delete_mode(before);
            }
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Makes the clients' outputs those of the displays.
    pub(super) fn follow_outputs(&mut self) {
        Output::show(&self.output, self.displays.main(), self.refresh_mhz);
        self.space
            .map_output(&self.output, self.displays.main().loc);
        let apart: Vec<(Display, Geometry)> = self
            .displays
            .apart()
            .skip(1)
            .map(|(display, area)| (display.clone(), area))
            .collect();
        let gone = |other: &mut Other| {
            !apart
                .iter()
                .any(|(display, _)| display.connector() == other.connector)
        };
        for global in self.displays.gone.drain(..) {
            self.display.remove_global::<Self>(global);
        }
        for other in self.displays.others.extract_if(.., gone) {
            self.space.unmap_output(&other.output);
            self.display.disable_global::<Self>(other.global.clone());
            self.displays.gone.push(other.global);
        }
        for (display, area) in apart {
            let known = self
                .displays
                .others
                .iter()
                .position(|other| other.connector == display.connector());
            let at = known.unwrap_or_else(|| {
                let output = Output::of_display(&display);
                self.displays.others.push(Other {
                    connector: display.connector().to_owned(),
                    global: output.create_global::<Self>(&self.display),
                    output,
                });
                self.displays.others.len() - 1
            });
            let output = &self.displays.others[at].output;
            Output::show(output, area, display.mode().refresh_mhz());
            self.space.map_output(output, area.loc);
        }
    }
}
