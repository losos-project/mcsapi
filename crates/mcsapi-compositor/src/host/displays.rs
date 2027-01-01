//! The displays that show the screen, each a part of it, and the
//! `wl_output` of each. The main display's is there for as long as the
//! session is, whichever display that is: panels and layer surfaces are on
//! it. Mirrored displays show the same, so clients see only the main one.

use mcsapi::Geometry;
use smithay::{
    output::Output,
    reexports::wayland_server::backend::GlobalId,
    utils::{Logical, Physical, Point, Size},
};

use super::{Host, backend::Backend, bounds::Bounds};
use mcsapi_shell::{Display, DisplayLayout, Shell};

mod nested;
mod outputs;
#[cfg(test)]
mod tests;

use nested::Nested;

/// A display beside the main one, as clients see it.
struct Other {
    connector: String,
    output: Output,
    global: GlobalId,
}

/// The displays of the session.
pub(super) struct Displays {
    /// The main one first, those turned off last.
    all: Vec<Display>,
    others: Vec<Other>,
    /// What stood for displays that are gone: a client may ask for one just
    /// as it goes, so it is taken away only at the next change.
    gone: Vec<GlobalId>,
    /// What a session in a window shows in place of real ones.
    nested: Nested,
}

impl Displays {
    pub(super) fn new(size: Size<i32, Physical>) -> Self {
        Self {
            all: Vec::new(),
            others: Vec::new(),
            gone: Vec::new(),
            nested: Nested::new((size.w, size.h)),
        }
    }

    /// Those that show a part of the screen of their own.
    fn apart(&self) -> impl Iterator<Item = (&Display, Geometry)> {
        let main = self.main();
        self.all
            .iter()
            .enumerate()
            .filter_map(move |(i, d)| Some((i, d, d.area()?)))
            .filter(move |(i, _, area)| *i == 0 || *area != main)
            .map(|(_, d, area)| (d, area))
    }

    /// What the main display shows.
    pub(super) fn main(&self) -> Geometry {
        self.all.first().and_then(Display::area).unwrap_or_default()
    }

    /// What a touchscreen covers: the display that is part of the computer.
    pub(super) fn touch(&self) -> Geometry {
        self.all
            .iter()
            .find(|d| d.is_built_in())
            .and_then(Display::area)
            .unwrap_or_else(|| self.main())
    }

    /// What the display closest to `point` shows, and the point there.
    fn closest(&self, point: Point<f64, Logical>) -> Option<(Geometry, Point<f64, Logical>)> {
        let far = |to: Point<f64, Logical>| {
            let by = to - point;
            by.x.hypot(by.y)
        };
        self.apart()
            .filter_map(|(_, area)| Some((area, Bounds(area).nearest(point)?)))
            .min_by(|(_, a), (_, b)| far(*a).total_cmp(&far(*b)))
    }

    /// The point some display shows that is closest to `point`.
    pub(super) fn nearest(&self, point: Point<f64, Logical>) -> Point<f64, Logical> {
        self.closest(point).map_or(point, |(_, on)| on)
    }

    /// What the display closest to `point` shows.
    pub(super) fn at(&self, point: Point<f64, Logical>) -> Geometry {
        self.closest(point)
            .map_or_else(|| self.main(), |(area, _)| area)
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Arranges the displays as the shell wants them.
    pub(super) fn arrange_displays(&mut self, layout: DisplayLayout) {
        match &mut self.backend {
            Backend::Winit(_) => self.displays.nested.arrange(layout),
            #[cfg(feature = "kms")]
            Backend::Kms(k) => k.set_layout(layout),
        }
        self.displays_changed();
    }

    /// The window the session runs in was resized.
    pub(super) fn window_resized(&mut self, size: Size<i32, Physical>) {
        self.displays.nested.resize((size.w, size.h));
        self.displays_changed();
    }

    /// Follows the displays after one was plugged in or out or arranged:
    /// tells clients and the shell, and brings the pointer back to one that
    /// is on.
    pub(super) fn displays_changed(&mut self) {
        self.redraw.dirty = true;
        let displays = match &self.backend {
            Backend::Winit(_) => self.displays.nested.displays(self.refresh_mhz),
            #[cfg(feature = "kms")]
            Backend::Kms(k) => {
                self.refresh_mhz = k.refresh_mhz();
                k.displays().to_vec()
            }
        };
        // None is connected: what was there last stays.
        if displays.iter().all(|d| d.area().is_none()) || displays == self.displays.all {
            return;
        }
        self.displays.all = displays;
        self.follow_outputs();
        self.pointer = self.displays.nearest(self.pointer);
        self.shell.set_displays(&self.displays.all);
        let size = DisplayLayout::bounds(&self.displays.all).size;
        self.shell.set_output((size.w, size.h));
        // Panels are placed again on the main display.
        self.sync();
    }

    /// What of the screen the display of `output` shows; `None` once it is
    /// gone.
    pub(super) fn displays_area(&self, output: &Output) -> Option<Geometry> {
        if *output == self.output {
            return Some(self.displays.main());
        }
        let other = self.displays.others.iter().find(|o| o.output == *output)?;
        self.space.output_geometry(&other.output)
    }
}
