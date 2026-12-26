//! Style sheets for web content.

use crate::{Style, font_list};

mod rules;

/// CSS for web content: custom properties plus rules for common elements.
///
/// Pages that already use `--x2mcsapi-*` variables pick up the theme
/// directly; other pages are restyled through element selectors, which
/// follow the components: ordinary buttons look like a secondary `Button`
/// from `mcsapi-components-gpui`, submit buttons like a primary one, fields
/// like an `Input`, and dialogs like a `Dialog`. Rules use `!important`
/// because they must win over the page's own stylesheet.
#[must_use]
pub fn web_css(style: &Style) -> String {
    style.web_properties() + rules::text() + rules::controls() + rules::surfaces()
}

impl Style {
    /// The theme as custom properties, which every rule takes its values from.
    fn web_properties(&self) -> String {
        let p = self.palette();
        let g = &self.geometry;
        let f = &self.fonts;
        format!(
            r":root {{
  color-scheme: {scheme};
  --x2mcsapi-background: {background};
  --x2mcsapi-foreground: {foreground};
  --x2mcsapi-card: {card};
  --x2mcsapi-muted: {muted};
  --x2mcsapi-muted-foreground: {muted_foreground};
  --x2mcsapi-primary: {primary};
  --x2mcsapi-primary-foreground: {primary_foreground};
  --x2mcsapi-secondary: {secondary};
  --x2mcsapi-hover: {hover};
  --x2mcsapi-destructive: {destructive};
  --x2mcsapi-destructive-foreground: {destructive_foreground};
  --x2mcsapi-border: {border};
  --x2mcsapi-ring: {ring};
  --x2mcsapi-overlay: {overlay};
  --x2mcsapi-selection: {selection};
  --x2mcsapi-radius: {control_radius}px;
  --x2mcsapi-card-radius: {card_radius}px;
  --x2mcsapi-border-width: {border_width}px;
  --x2mcsapi-ring-width: {ring_width}px;
  --x2mcsapi-control-height: {control_height}px;
  --x2mcsapi-control-padding-x: {control_padding_x}px;
  --x2mcsapi-small-control-height: {small_control_height}px;
  --x2mcsapi-small-padding-x: {small_padding_x}px;
  --x2mcsapi-input-padding: {input_padding_y}px {input_padding_x}px;
  --x2mcsapi-card-padding: {card_padding}px;
  --x2mcsapi-font: {font};
  --x2mcsapi-font-weight: {weight};
  --x2mcsapi-font-size: {body_size}px;
  --x2mcsapi-small-font-size: {small_size}px;
  --x2mcsapi-mono: {mono};
  --x2mcsapi-mono-size: {mono_size}px;
  accent-color: var(--x2mcsapi-primary);
  scrollbar-color: var(--x2mcsapi-border) var(--x2mcsapi-background);
}}
",
            scheme = self.scheme.as_str(),
            background = p.background,
            foreground = p.foreground,
            card = p.card,
            muted = p.muted,
            muted_foreground = p.muted_foreground,
            primary = p.primary,
            primary_foreground = p.primary_foreground,
            secondary = p.secondary,
            hover = p.hover,
            destructive = p.destructive,
            destructive_foreground = p.destructive_foreground,
            border = p.border,
            ring = p.ring,
            overlay = p.overlay,
            selection = p.selection,
            control_radius = g.control_radius,
            card_radius = g.card_radius,
            border_width = g.border_width,
            ring_width = g.ring_width,
            control_height = g.control_height,
            control_padding_x = g.control_padding_x,
            small_control_height = g.small_control_height,
            small_padding_x = g.small_padding_x,
            input_padding_y = g.input_padding_y,
            input_padding_x = g.input_padding_x,
            card_padding = g.card_padding,
            font = font_list(&f.proportional),
            weight = f.weight,
            body_size = f.body_size,
            small_size = f.small_size,
            mono = font_list(&f.monospace),
            mono_size = f.monospace_size,
        )
    }
}
