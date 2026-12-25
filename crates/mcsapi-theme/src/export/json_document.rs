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
///  "palette":{"background":"#0a0e12",...},
///  "tokens":{"background":"#0a0e12",...,"radius":6},
///  "fonts":{"sans":"Inter",...},"icons":{"theme":"Papirus-Dark",...},
///  "portal":{"color_scheme":1,"accent_color":[0.28,0.7,0.75],"contrast":0}}
/// ```
#[must_use]
pub fn json(id: &str, theme: &Theme) -> String {
    let p = &theme.palette;
    let t = theme.tokens();
    let f = &theme.fonts;
    let i = &theme.icons;
    let portal = portal(theme);
    let colors = |pairs: &[(&str, Color)]| {
        pairs
            .iter()
            .map(|(name, color)| format!("\"{name}\":\"{color}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let palette = colors(&[
        ("background", p.background),
        ("surface", p.surface),
        ("foreground", p.foreground),
        ("border", p.border),
        ("accent", p.accent),
        ("destructive", p.destructive),
    ]);
    let tokens = colors(&named(&t));
    let (r, g, b) = portal.accent_color;
    format!(
        "{{\"id\":{id},\"name\":{name},\"scheme\":\"{scheme}\",\
         \"palette\":{{{palette}}},\
         \"tokens\":{{{tokens},\"radius\":{radius}}},\
         \"fonts\":{{\"sans\":{sans},\"sans_weight\":{weight},\"monospace\":{mono},\
         \"size\":{size},\"small_size\":{small},\"monospace_size\":{mono_size}}},\
         \"icons\":{{\"theme\":{icons},\"cursor\":{cursor},\"cursor_size\":{cursor_size}}},\
         \"portal\":{{\"color_scheme\":{color_scheme},\"accent_color\":[{r},{g},{b}],\
         \"contrast\":{contrast}}}}}\n",
        id = json_string(id),
        name = json_string(&theme.name),
        scheme = theme.scheme.as_str(),
        radius = t.radius,
        sans = json_string(&f.sans),
        weight = f.sans_weight,
        mono = json_string(&f.monospace),
        size = f.size,
        small = f.small_size,
        mono_size = f.monospace_size,
        icons = json_string(&i.theme),
        cursor = json_string(&i.cursor),
        cursor_size = i.cursor_size,
        color_scheme = portal.color_scheme,
        contrast = portal.contrast,
    )
}
