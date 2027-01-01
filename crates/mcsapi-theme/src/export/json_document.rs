//! The theme as JSON.

use std::fmt::Write as _;

use super::{named, portal};
use crate::{Color, Theme};

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The theme and its derived tokens as JSON, for consumers in other
/// languages. Colors are `#rrggbb` or `#rrggbbaa` strings.
///
/// ```json
/// {"id":"derisk-dark","name":"Derisk Dark","scheme":"dark",
///  "density":"roomy","palette":{"background":"#0a0e12",...},
///  "tokens":{"background":"#0a0e12",...,"radius":6},
///  "fonts":{"sans":"Slop Sans",...},"icons":{"theme":"Papirus-Dark",...},
///  "portal":{"color_scheme":1,"accent_color":[0.28,0.7,0.75],"contrast":0}}
/// ```
#[must_use]
pub fn json(id: &str, theme: &Theme) -> String {
    let tokens = theme.tokens();
    let fonts = &theme.fonts;
    let icons = &theme.icons;
    let portal = portal(theme);
    let colors = |pairs: &[(&str, Color)]| {
        pairs
            .iter()
            .map(|(name, color)| format!("\"{name}\":\"{color}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let palette_colors = colors(&[
        ("background", theme.palette.background),
        ("surface", theme.palette.surface),
        ("foreground", theme.palette.foreground),
        ("border", theme.palette.border),
        ("accent", theme.palette.accent),
        ("destructive", theme.palette.destructive),
    ]);
    let token_colors = colors(&named(&tokens));
    let (red, green, blue) = portal.accent_color;
    format!(
        "{{\"id\":{id},\"name\":{name},\"scheme\":\"{scheme}\",\
         \"density\":\"{density}\",\"palette\":{{{palette_colors}}},\
         \"tokens\":{{{token_colors},\"radius\":{radius}}},\
         \"fonts\":{{\"sans\":{sans},\"sans_weight\":{weight},\"monospace\":{mono},\
         \"size\":{size},\"small_size\":{small},\"monospace_size\":{mono_size}}},\
         \"icons\":{{\"theme\":{icon_theme},\"cursor\":{cursor},\"cursor_size\":{cursor_size}}},\
         \"portal\":{{\"color_scheme\":{color_scheme},\"accent_color\":[{red},{green},{blue}],\
         \"contrast\":{contrast}}}}}\n",
        id = json_string(id),
        name = json_string(&theme.name),
        scheme = theme.scheme.as_str(),
        density = theme.density.as_str(),
        radius = tokens.radius,
        sans = json_string(&fonts.sans),
        weight = fonts.sans_weight,
        mono = json_string(&fonts.monospace),
        size = fonts.size,
        small = fonts.small_size,
        mono_size = fonts.monospace_size,
        icon_theme = json_string(&icons.theme),
        cursor = json_string(&icons.cursor),
        cursor_size = icons.cursor_size,
        color_scheme = portal.color_scheme,
        contrast = portal.contrast,
    )
}
