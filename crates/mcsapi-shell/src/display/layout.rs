//! How the shell wants the displays arranged, and what that comes to.

use mcsapi::Geometry;

use super::{Display, DisplayMode};

mod beside;

/// What the shell wants of one display.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DisplayChoice {
    connector: String,
    mode: Option<DisplayMode>,
    at: Option<(i32, i32)>,
    off: bool,
}

impl DisplayChoice {
    /// The display on `connector`, on, at the mode it prefers and to the
    /// right of the others.
    #[must_use]
    pub fn new(connector: impl Into<String>) -> Self {
        Self {
            connector: connector.into(),
            ..Self::default()
        }
    }

    /// Sets the mode to show. One the display does not have, or `None`, is
    /// the one it prefers.
    #[must_use]
    pub fn mode(mut self, mode: Option<DisplayMode>) -> Self {
        self.mode = mode;
        self
    }

    /// Sets where its top-left corner goes, or as near to there as it
    /// touches another display.
    #[must_use]
    pub fn at(mut self, corner: Option<(i32, i32)>) -> Self {
        self.at = corner;
        self
    }

    /// Sets whether it is turned off. The last display stays on.
    #[must_use]
    pub fn off(mut self, off: bool) -> Self {
        self.off = off;
        self
    }
}

/// How the displays share the screen ([`Command::Displays`](crate::Command::Displays)).
/// A session starts mirrored, so that a shell which knows nothing of
/// several displays shows on all of them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisplayLayout {
    mirrored: bool,
    displays: Vec<DisplayChoice>,
}

/// Where a display was put, if anybody did, and how big its picture is.
struct Wanted {
    at: Option<(i32, i32)>,
    size: (i32, i32),
}

impl Default for DisplayLayout {
    fn default() -> Self {
        Self {
            mirrored: true,
            displays: Vec::new(),
        }
    }
}

impl DisplayLayout {
    /// The main display first. Those not named in `displays` follow, each
    /// on, at its preferred mode and to the right of the ones before.
    /// Mirrored, all show the same picture, the size of the main one.
    #[must_use]
    pub fn new(mirrored: bool, displays: Vec<DisplayChoice>) -> Self {
        Self { mirrored, displays }
    }

    /// `displays` as this layout has them: the main one first and those
    /// turned off last, each with its mode and its area. Unless mirrored,
    /// each area touches another and covers none
    /// ([`DisplayLayout::beside`]). The screen starts at (0, 0).
    #[must_use]
    pub fn arrange(&self, displays: Vec<Display>) -> Vec<Display> {
        let mut displays: Vec<(DisplayChoice, Display)> = displays
            .into_iter()
            .map(|display| (self.choice(&display.connector), display))
            .collect();
        displays.sort_by_key(|(choice, display)| (choice.off, self.place(&display.connector)));
        for (choice, display) in &mut displays {
            display.mode = display.mode_for(choice.mode);
        }
        // The last one stays on.
        let on = displays.iter().filter(|(choice, _)| !choice.off).count();
        let wanted: Vec<_> = displays
            .iter()
            .take(on.max(1))
            .map(|(choice, display)| Wanted {
                at: choice.at,
                size: display.mode.size(),
            })
            .collect();
        let areas = if self.mirrored {
            let main = wanted.first().map(|wanted| wanted.size);
            let main = main.map(|size| Geometry::new((0, 0).into(), size.into()));
            main.into_iter().cycle().take(wanted.len()).collect()
        } else {
            Self::places(&wanted)
        };
        let mut areas = areas.into_iter();
        let mut done: Vec<Display> = displays.into_iter().map(|(_, display)| display).collect();
        for display in &mut done {
            display.area = areas.next();
        }
        let corner = Self::bounds(&done).loc;
        for area in done.iter_mut().filter_map(|display| display.area.as_mut()) {
            area.loc -= corner;
        }
        done
    }

    /// The smallest rectangle around every display that is on.
    #[must_use]
    pub fn bounds(displays: &[Display]) -> Geometry {
        displays
            .iter()
            .filter_map(|display| display.area)
            .reduce(Geometry::merge)
            .unwrap_or_default()
    }

    fn place(&self, connector: &str) -> usize {
        self.displays
            .iter()
            .position(|choice| choice.connector == connector)
            .unwrap_or(self.displays.len())
    }

    fn choice(&self, connector: &str) -> DisplayChoice {
        self.displays
            .get(self.place(connector))
            .cloned()
            .unwrap_or_default()
    }
}
