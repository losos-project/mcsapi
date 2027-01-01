//! Theme files.
//!
//! A theme file is a small subset of TOML, so TOML editors highlight it and
//! TOML tools can read it, without this crate depending on a TOML parser:
//! `[section]` headers, `key = value` lines, and `#` comments. Values are
//! double-quoted strings (with `\"` and `\\` escapes, and no others: no
//! value in a theme needs a line break), numbers, or `true` and
//! `false`. Every key is optional; missing ones come from the theme named by
//! `inherits`, or from `derisk-dark` when there is none.
//!
//! ```toml
//! name = "Derisk Dark"
//! scheme = "dark"            # or "light"
//! inherits = "derisk-dark"   # another theme ID; omitted when complete
//!
//! [colors]
//! background = "#0a0e12"
//! surface = "#1e2832"
//! foreground = "#e2e8f0"
//! border = "#212c36"         # drawn as is around cards and fields
//! accent = "#48b3c0"         # or a built-in accent name such as "sky"
//! destructive = "#dc2626"
//!
//! [fonts]
//! sans = "Slop Sans"
//! sans_weight = 400
//! monospace = "Hack"
//! size = 14
//! small_size = 12
//! monospace_size = 12
//!
//! [icons]
//! theme = "Adwaita"
//! cursor = "Adwaita"
//! cursor_size = 24
//!
//! [shape]
//! radius = 6              # controls; cards are two more
//! ```
//!
//! Unknown keys and sections are reported as [`Warning`]s rather than errors,
//! so a theme written for a newer version still loads. A value of the wrong
//! type, or out of range, is an error: it would otherwise silently fall back
//! to the inherited value.

use std::fmt;

use crate::Theme;

mod apply;
mod lines;
mod values;
mod write;

pub(crate) use apply::parse;
pub(crate) use write::write;

/// A parsed theme and anything in the file that was ignored.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    /// The theme.
    pub theme: Theme,
    /// Keys that were ignored.
    pub warnings: Vec<Warning>,
}

/// A line that was ignored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Warning {
    /// 1-based line number.
    pub line: usize,
    /// What was ignored.
    pub message: String,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.line, self.message)
    }
}

/// Why a theme file is invalid.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error, miette::Diagnostic)]
#[error("{line}: {message}")]
#[diagnostic(code(mcsapi_theme::parse))]
pub struct ParseError {
    /// 1-based line number.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}
