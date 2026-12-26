//! What the value of a key in a theme file may be.

use mcsapi_nearest::Nearest;

use super::{
    ParseError,
    lines::{Entry, Value, qualified},
};
use crate::{Color, Scheme};

impl Entry {
    /// The entry's key, as messages and warnings name it.
    pub(super) fn name(&self) -> String {
        qualified(&self.section, &self.key)
    }

    fn error(&self, message: impl std::fmt::Display) -> ParseError {
        ParseError {
            line: self.line,
            message: format!("{}: {message}", self.name()),
        }
    }

    fn wrong_type(&self, expected: &str) -> ParseError {
        self.error(format!(
            "expected {expected}, found {}",
            self.value.describe()
        ))
    }

    fn text(&self) -> Result<&str, ParseError> {
        match &self.value {
            Value::Text(text) => Ok(text),
            _ => Err(self.wrong_type("a string")),
        }
    }

    fn number(&self, min: f64, max: f64) -> Result<f64, ParseError> {
        match self.value {
            Value::Number(n) if (min..=max).contains(&n) => Ok(n),
            Value::Number(_) => Err(self.error(format!("must be between {min} and {max}"))),
            _ => Err(self.wrong_type("a number")),
        }
    }

    /// A whole number from `min` to `max`.
    pub(super) fn integer<T>(&self, min: T, max: T) -> Result<T, ParseError>
    where
        T: Into<f64>,
        f64: Nearest<T>,
    {
        let number = self.number(min.into(), max.into())?;
        if number.fract() == 0.0 {
            Ok(number.nearest())
        } else {
            Err(self.error("must be a whole number"))
        }
    }

    /// The size of a font.
    pub(super) fn font_size(&self) -> Result<f32, ParseError> {
        self.number(6.0, 72.0).map(Nearest::nearest)
    }

    /// A color as hexadecimal digits, or the name of a built-in accent.
    pub(super) fn color(&self) -> Result<Color, ParseError> {
        let text = self.text()?;
        crate::accent(text)
            .map_or_else(|| text.parse::<Color>(), Ok)
            .map_err(|e| self.error(e))
    }

    pub(super) fn scheme(&self) -> Result<Scheme, ParseError> {
        Scheme::parse(self.text()?).ok_or_else(|| self.error("must be \"dark\" or \"light\""))
    }

    /// Text without line breaks. Names end up as lines of GTK's settings.ini
    /// and in environment variables, where a line break would let a downloaded
    /// theme add settings of its own (`gtk-modules=` loads code into every GTK
    /// app).
    pub(super) fn single_line(&self) -> Result<String, ParseError> {
        let text = self.text()?;
        if text.chars().any(char::is_control) {
            Err(self.error("must not contain line breaks or control characters"))
        } else {
            Ok(text.to_owned())
        }
    }

    /// The name of a font family.
    pub(super) fn family(&self) -> Result<String, ParseError> {
        let text = self.single_line()?;
        if text.trim().is_empty() {
            Err(self.error("must name a font family"))
        } else {
            Ok(text)
        }
    }

    /// An icon or cursor theme, which is a directory name under icons/.
    pub(super) fn directory(&self) -> Result<String, ParseError> {
        let text = self.single_line()?;
        if text.is_empty() || text.contains('/') || text == "." || text == ".." {
            Err(self.error("must be an icon theme directory name"))
        } else {
            Ok(text)
        }
    }
}
