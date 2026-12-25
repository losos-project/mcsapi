//! Writing a theme as a theme file.

use crate::Theme;

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Writes every field of `theme`.
pub(crate) fn write(theme: &Theme) -> String {
    let p = &theme.palette;
    let f = &theme.fonts;
    let i = &theme.icons;
    format!(
        "name = {name}\n\
         scheme = \"{scheme}\"\n\
         \n\
         [colors]\n\
         background = \"{background}\"\n\
         surface = \"{surface}\"\n\
         foreground = \"{foreground}\"\n\
         border = \"{border}\"\n\
         accent = \"{accent}\"\n\
         destructive = \"{destructive}\"\n\
         \n\
         [fonts]\n\
         sans = {sans}\n\
         sans_weight = {sans_weight}\n\
         monospace = {monospace}\n\
         size = {size}\n\
         small_size = {small_size}\n\
         monospace_size = {monospace_size}\n\
         \n\
         [icons]\n\
         theme = {icons}\n\
         cursor = {cursor}\n\
         cursor_size = {cursor_size}\n\
         \n\
         [shape]\n\
         radius = {radius}\n",
        name = quote(&theme.name),
        scheme = theme.scheme.as_str(),
        background = p.background,
        surface = p.surface,
        foreground = p.foreground,
        border = p.border,
        accent = p.accent,
        destructive = p.destructive,
        sans = quote(&f.sans),
        sans_weight = f.sans_weight,
        monospace = quote(&f.monospace),
        size = f.size,
        small_size = f.small_size,
        monospace_size = f.monospace_size,
        icons = quote(&i.theme),
        cursor = quote(&i.cursor),
        cursor_size = i.cursor_size,
        radius = theme.radius,
    )
}
