//! Setting what a theme file says on the theme it inherits.

use super::{
    ParseError, Parsed, Warning,
    lines::{Entry, Value, qualified, tokenize},
};
use crate::{Color, Scheme, Theme};

/// Parses `text`, taking the theme named by `inherits` from `resolve`.
pub(crate) fn parse(
    text: &str,
    mut resolve: impl FnMut(&str) -> Option<Theme>,
) -> Result<Parsed, ParseError> {
    let entries = tokenize(text)?;
    let mut theme = match entries
        .iter()
        .find(|e| e.section.is_empty() && e.key == "inherits")
    {
        Some(entry) => {
            let Value::Text(id) = &entry.value else {
                return Err(ParseError {
                    line: entry.line,
                    message: "inherits must be a theme ID in quotes".to_owned(),
                });
            };
            resolve(id).ok_or_else(|| ParseError {
                line: entry.line,
                message: format!("inherits an unknown theme {id}"),
            })?
        }
        None => Theme::dark(),
    };
    // A file that changes the scheme but not the accent keeps the inherited
    // accent, re-checked for contrast against its own background below.
    let mut accent_set = false;
    let mut warnings = Vec::new();
    for entry in &entries {
        let Entry {
            line,
            section,
            key,
            value,
        } = entry;
        let name = qualified(section, key);
        let error = |message: String| ParseError {
            line: *line,
            message: format!("{name}: {message}"),
        };
        let wrong_type =
            |expected: &str| error(format!("expected {expected}, found {}", value.describe()));
        let text = || match value {
            Value::Text(text) => Ok(text.as_str()),
            _ => Err(wrong_type("a string")),
        };
        let number = |min: f64, max: f64| match value {
            Value::Number(n) if (min..=max).contains(n) => Ok(*n),
            Value::Number(_) => Err(error(format!("must be between {min} and {max}"))),
            _ => Err(wrong_type("a number")),
        };
        let integer = |min: f64, max: f64| {
            number(min, max).and_then(|n| {
                if n.fract() == 0.0 {
                    Ok(n)
                } else {
                    Err(error("must be a whole number".to_owned()))
                }
            })
        };
        let color = || {
            let text = text()?;
            crate::accent(text)
                .map(Ok)
                .unwrap_or_else(|| text.parse::<Color>())
                .map_err(|e| error(e.to_string()))
        };
        // Names end up as lines of GTK's settings.ini and in environment
        // variables, where a line break would let a downloaded theme add
        // settings of its own (`gtk-modules=` loads code into every GTK app).
        let single_line = || {
            let text = text()?;
            if text.chars().any(char::is_control) {
                Err(error(
                    "must not contain line breaks or control characters".to_owned(),
                ))
            } else {
                Ok(text.to_owned())
            }
        };
        let family = || {
            let text = single_line()?;
            if text.trim().is_empty() {
                Err(error("must name a font family".to_owned()))
            } else {
                Ok(text)
            }
        };
        // Icon and cursor themes are directory names under icons/.
        let directory = || {
            let text = single_line()?;
            if text.is_empty() || text.contains('/') || text == "." || text == ".." {
                Err(error("must be an icon theme directory name".to_owned()))
            } else {
                Ok(text)
            }
        };
        let palette = &mut theme.palette;
        match (section.as_str(), key.as_str()) {
            ("", "inherits") => {}
            ("", "name") => theme.name = single_line()?,
            ("", "scheme") => {
                theme.scheme = Scheme::parse(text()?)
                    .ok_or_else(|| error("must be \"dark\" or \"light\"".to_owned()))?;
            }
            ("colors", "background") => palette.background = color()?,
            ("colors", "surface") => palette.surface = color()?,
            ("colors", "foreground") => palette.foreground = color()?,
            ("colors", "border") => palette.border = color()?,
            ("colors", "accent") => {
                palette.accent = color()?;
                accent_set = true;
            }
            ("colors", "destructive") => palette.destructive = color()?,
            ("fonts", "sans") => theme.fonts.sans = family()?,
            // CSS weights run from 1 to 1000.
            ("fonts", "sans_weight") => theme.fonts.sans_weight = integer(1.0, 1000.0)? as u16,
            ("fonts", "monospace") => theme.fonts.monospace = family()?,
            ("fonts", "size") => theme.fonts.size = number(6.0, 72.0)? as f32,
            ("fonts", "small_size") => theme.fonts.small_size = number(6.0, 72.0)? as f32,
            ("fonts", "monospace_size") => theme.fonts.monospace_size = number(6.0, 72.0)? as f32,
            ("icons", "theme") => theme.icons.theme = directory()?,
            ("icons", "cursor") => theme.icons.cursor = directory()?,
            ("icons", "cursor_size") => theme.icons.cursor_size = integer(8.0, 256.0)? as u16,
            ("shape", "radius") => theme.radius = integer(0.0, 32.0)? as u8,
            _ => warnings.push(Warning {
                line: *line,
                message: format!("unknown key {name} ignored"),
            }),
        }
    }
    if !accent_set {
        // An inherited accent was legible on the inherited background; this
        // file may have changed the background under it.
        let accent = theme.palette.accent;
        theme = theme.with_accent(accent);
    }
    Ok(Parsed { theme, warnings })
}
