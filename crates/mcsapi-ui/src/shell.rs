//! What egui chrome shares with the rest of the desktop: the shell
//! [`Theme`] as egui colors, and the keyboard focus ring.

use egui::Color32;

/// The five shell colors, as egui draws them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Theme {
    /// Background of the page.
    pub background: Color32,
    /// Background of raised surfaces.
    pub surface: Color32,
    /// Text color.
    pub foreground: Color32,
    /// Borders and separators.
    pub border: Color32,
    /// The accent: what is selected or focused.
    pub accent: Color32,
}

impl Default for Theme {
    /// The shell colors of the default theme, `derisk-dark`.
    fn default() -> Self {
        Self::from(&mcsapi_theme::Theme::dark())
    }
}

fn color32(color: mcsapi_theme::Color) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

impl From<&mcsapi_theme::Theme> for Theme {
    /// The shell colors of a full theme from the theming engine. Fonts, icons,
    /// the radius and the destructive color are not shell colors; components
    /// read them from the theme itself.
    fn from(theme: &mcsapi_theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            background: color32(p.background),
            surface: color32(p.surface),
            foreground: color32(p.foreground),
            border: color32(p.border),
            accent: color32(p.accent),
        }
    }
}

impl Theme {
    /// The theming engine's palette for these shell colors, with the default
    /// destructive color.
    pub fn palette(&self) -> mcsapi_theme::Palette {
        let color = |c: Color32| {
            let [r, g, b, a] = c.to_srgba_unmultiplied();
            mcsapi_theme::Color::rgba(r, g, b, a)
        };
        mcsapi_theme::Palette {
            background: color(self.background),
            surface: color(self.surface),
            foreground: color(self.foreground),
            border: color(self.border),
            accent: color(self.accent),
            destructive: mcsapi_theme::Theme::dark().palette.destructive,
        }
    }
}

/// Outlines the focused widget while the keyboard (or a screen reader) is
/// moving focus, so Tab navigation shows where it is. egui only shades a
/// focused widget like a pressed one, which is easy to miss. Pointer input
/// hides the ring again. Call at the end of a frame.
pub fn paint_focus_ring(ctx: &egui::Context, color: egui::Color32) {
    let keyboard_id = egui::Id::new("mcsapi-focus-ring-keyboard");
    let latest = ctx.input(|i| {
        i.events.iter().rev().find_map(|e| match e {
            egui::Event::Key { pressed: true, .. } | egui::Event::AccessKitActionRequest(_) => {
                Some(true)
            }
            egui::Event::PointerButton { .. } => Some(false),
            _ => None,
        })
    });
    let keyboard = match latest {
        Some(keyboard) => {
            ctx.data_mut(|d| d.insert_temp(keyboard_id, keyboard));
            keyboard
        }
        None => ctx.data(|d| d.get_temp(keyboard_id)).unwrap_or(false),
    };
    let Some(rect) = keyboard
        .then(|| ctx.memory(|m| m.focused()))
        .flatten()
        .and_then(|id| ctx.read_response(id))
        .map(|r| r.rect)
    else {
        return;
    };
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("mcsapi-focus-ring"),
    ))
    .rect_stroke(
        rect.expand(2.0),
        4,
        egui::Stroke::new(2.5, color),
        egui::StrokeKind::Outside,
    );
}
