//! Setting what a theme file says on the theme it inherits.

use super::{
    ParseError, Parsed, Warning,
    lines::{Entry, Value, tokenize},
};
use crate::Theme;

/// Parses `text`, taking the theme named by `inherits` from `resolve`.
pub(crate) fn parse(
    text: &str,
    resolve: impl FnMut(&str) -> Option<Theme>,
) -> Result<Parsed, ParseError> {
    let entries = tokenize(text)?;
    let mut theme = inherited(&entries, resolve)?;
    let mut warnings = Vec::new();
    for entry in &entries {
        if !entry.set_on(&mut theme)? {
            warnings.push(Warning {
                line: entry.line,
                message: format!("unknown key {} ignored", entry.name()),
            });
        }
    }
    // An inherited accent was legible on the inherited background; this file
    // may have changed the background under it.
    let is_accent = |entry: &Entry| entry.section == "colors" && entry.key == "accent";
    if !entries.iter().any(is_accent) {
        let accent = theme.palette.accent;
        theme = theme.with_accent(accent);
    }
    Ok(Parsed { theme, warnings })
}

/// The theme that the file starts from.
fn inherited(
    entries: &[Entry],
    mut resolve: impl FnMut(&str) -> Option<Theme>,
) -> Result<Theme, ParseError> {
    let Some(entry) = entries
        .iter()
        .find(|entry| entry.section.is_empty() && entry.key == "inherits")
    else {
        return Ok(Theme::dark());
    };
    let error = |message| ParseError {
        line: entry.line,
        message,
    };
    let Value::Text(id) = &entry.value else {
        return Err(error("inherits must be a theme ID in quotes".to_owned()));
    };
    resolve(id).ok_or_else(|| error(format!("inherits an unknown theme {id}")))
}

impl Entry {
    /// Sets the entry's key on `theme`, and returns whether there is such a key.
    fn set_on(&self, theme: &mut Theme) -> Result<bool, ParseError> {
        let (palette, fonts, icons) = (&mut theme.palette, &mut theme.fonts, &mut theme.icons);
        match (self.section.as_str(), self.key.as_str()) {
            ("", "inherits") => {}
            ("", "name") => theme.name = self.single_line()?,
            ("", "scheme") => theme.scheme = self.scheme()?,
            ("colors", "background") => palette.background = self.color()?,
            ("colors", "surface") => palette.surface = self.color()?,
            ("colors", "foreground") => palette.foreground = self.color()?,
            ("colors", "border") => palette.border = self.color()?,
            ("colors", "accent") => palette.accent = self.color()?,
            ("colors", "destructive") => palette.destructive = self.color()?,
            ("fonts", "sans") => fonts.sans = self.family()?,
            // CSS weights run from 1 to 1000.
            ("fonts", "sans_weight") => fonts.sans_weight = self.integer(1, 1000)?,
            ("fonts", "monospace") => fonts.monospace = self.family()?,
            ("fonts", "size") => fonts.size = self.font_size()?,
            ("fonts", "small_size") => fonts.small_size = self.font_size()?,
            ("fonts", "monospace_size") => fonts.monospace_size = self.font_size()?,
            ("icons", "theme") => icons.theme = self.directory()?,
            ("icons", "cursor") => icons.cursor = self.directory()?,
            ("icons", "cursor_size") => icons.cursor_size = self.integer(8, 256)?,
            ("shape", "radius") => theme.radius = self.integer(0, 32)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}
