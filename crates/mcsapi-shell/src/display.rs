//! The displays of a session: what each of them is and can show.

use mcsapi::Geometry;

mod layout;

pub use layout::{DisplayChoice, DisplayLayout};

/// A size and refresh rate a display can show.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DisplayMode {
    width: i32,
    height: i32,
    refresh_mhz: u32,
}

impl DisplayMode {
    /// A mode of `width` by `height` pixels at a rate in millihertz (60 Hz
    /// is 60 000).
    #[must_use]
    pub fn new((width, height): (i32, i32), refresh_mhz: u32) -> Self {
        Self {
            width,
            height,
            refresh_mhz,
        }
    }

    /// Width and height in pixels.
    #[must_use]
    pub fn size(self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// The refresh rate in millihertz.
    #[must_use]
    pub fn refresh_mhz(self) -> u32 {
        self.refresh_mhz
    }
}

/// What a display says it is, which stays the same when it is plugged in
/// somewhere else. Each part is empty where the display does not say.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DisplayIdentity {
    make: String,
    model: String,
    serial: String,
}

impl DisplayIdentity {
    /// A display by its maker's three letters (`DEL`), its model's name
    /// (`DELL U2720Q`) and its serial number.
    #[must_use]
    pub fn new(make: String, model: String, serial: String) -> Self {
        Self {
            make,
            model,
            serial,
        }
    }

    /// The maker's three letters.
    #[must_use]
    pub fn make(&self) -> &str {
        &self.make
    }

    /// The model's name.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// The serial number.
    #[must_use]
    pub fn serial(&self) -> &str {
        &self.serial
    }
}

/// A connected display.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Display {
    connector: String,
    identity: DisplayIdentity,
    modes: Vec<DisplayMode>,
    mode: DisplayMode,
    area: Option<Geometry>,
}

impl Display {
    /// A display plugged into `connector` (`DP-1`, `eDP-1`) with every mode
    /// it can show, the one it prefers first. It is off until a
    /// [`DisplayLayout`] arranges it.
    #[must_use]
    pub fn new(connector: String, identity: DisplayIdentity, modes: Vec<DisplayMode>) -> Self {
        Self {
            connector,
            identity,
            mode: modes.first().copied().unwrap_or_default(),
            modes,
            area: None,
        }
    }

    /// The connector it is plugged into.
    #[must_use]
    pub fn connector(&self) -> &str {
        &self.connector
    }

    /// Which display it is.
    #[must_use]
    pub fn identity(&self) -> &DisplayIdentity {
        &self.identity
    }

    /// Every mode it can show, the one it prefers first.
    #[must_use]
    pub fn modes(&self) -> &[DisplayMode] {
        &self.modes
    }

    /// The mode it shows.
    #[must_use]
    pub fn mode(&self) -> DisplayMode {
        self.mode
    }

    /// What it shows of the screen; `None` while it is turned off.
    #[must_use]
    pub fn area(&self) -> Option<Geometry> {
        self.area
    }

    /// The mode among those it has for `wanted`: the same size, at the
    /// nearest refresh rate. Its preferred mode where it has no such size.
    #[must_use]
    pub fn mode_for(&self, wanted: Option<DisplayMode>) -> DisplayMode {
        wanted
            .and_then(|wanted| {
                self.modes
                    .iter()
                    .filter(|mode| mode.size() == wanted.size())
                    .min_by_key(|mode| mode.refresh_mhz.abs_diff(wanted.refresh_mhz))
            })
            .or(self.modes.first())
            .copied()
            .unwrap_or(self.mode)
    }

    /// Whether it is part of the computer, as a laptop's own screen is.
    #[must_use]
    pub fn is_built_in(&self) -> bool {
        ["eDP", "LVDS", "DSI"]
            .iter()
            .any(|kind| self.connector.starts_with(kind))
    }
}

#[cfg(test)]
mod tests;
