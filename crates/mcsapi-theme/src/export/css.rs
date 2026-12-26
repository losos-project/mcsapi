//! The theme as CSS custom properties.

use std::fmt::Write as _;

use super::named;
use crate::Theme;

/// The tokens as CSS custom properties on `:root`, under shadcn/ui's names
/// (`--background`, `--muted-foreground`, `--radius`, ...), plus the fonts
/// and text sizes.
///
/// This is one design-token set for the desktop and the web: a page built
/// on shadcn's variables, as the LosOS web interface's look is, takes the
/// desktop theme by loading this before its own styles, and both draw from
/// the same values. Colors are `#rrggbb` or `#rrggbbaa`; `--radius` is the
/// card radius, as shadcn's is, and `--radius-control` the controls'.
///
/// ```
/// let css = mcsapi_theme::export::css_variables(&mcsapi_theme::Theme::dark());
/// assert!(css.contains("--primary: #48b3c0;"));
/// assert!(css.contains("--radius: 8px;"));
/// ```
#[must_use]
pub fn css_variables(theme: &Theme) -> String {
    let t = theme.tokens();
    let f = &theme.fonts;
    let mut css = String::from(":root {\n");
    let _ = writeln!(css, "  color-scheme: {};", theme.scheme.as_str());
    for (name, color) in named(&t) {
        let _ = writeln!(css, "  --{}: {color};", name.replace('_', "-"));
    }
    let _ = writeln!(css, "  --radius: {}px;", u16::from(t.radius) + 2);
    let _ = writeln!(css, "  --radius-control: {}px;", t.radius);
    let _ = writeln!(css, "  --font-sans: {};", css_string(&f.sans));
    let _ = writeln!(css, "  --font-sans-weight: {};", f.sans_weight);
    let _ = writeln!(css, "  --font-mono: {};", css_string(&f.monospace));
    let _ = writeln!(css, "  --text-sm: {}px;", f.size);
    let _ = writeln!(css, "  --text-xs: {}px;", f.small_size);
    let _ = writeln!(css, "  --text-mono: {}px;", f.monospace_size);
    css.push_str("}\n");
    css
}

/// A CSS string literal: quotes and backslashes escaped, line breaks (which
/// a string may not hold) dropped.
fn css_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\n' | '\r' | '\u{c}' => {}
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
