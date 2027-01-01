//! The sizes of the components and the fonts they draw with.

use mcsapi_theme::{Density, Fonts as ThemeFonts, Tokens};
use mcsapi_ui::controls::ButtonSize;

/// Sizes of the rendered components, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// Height of a default button.
    pub control_height: f32,
    /// Horizontal padding of a default button.
    pub control_padding_x: f32,
    /// Height of a small button, used for compact controls.
    pub small_control_height: f32,
    /// Horizontal padding of a small button.
    pub small_padding_x: f32,
    /// Horizontal padding inside a text field.
    pub input_padding_x: f32,
    /// Vertical padding inside a text field.
    pub input_padding_y: f32,
    /// Padding inside a card.
    pub card_padding: f32,
    /// Corner radius of controls.
    pub control_radius: f32,
    /// Corner radius of cards, dialogs and menus.
    pub card_radius: f32,
    /// Width of borders.
    pub border_width: f32,
    /// Width of the focus ring.
    pub ring_width: f32,
}

impl Geometry {
    /// The sizes the components have with `tokens` at `density`.
    #[must_use]
    pub fn of(tokens: &Tokens, density: Density) -> Self {
        let (control, small) = (ButtonSize::Default, ButtonSize::Sm);
        let radius = f32::from(tokens.radius);
        Self {
            control_height: density.control(control.height()),
            control_padding_x: density.space(control.padding_x()),
            small_control_height: density.control(small.height()),
            small_padding_x: density.space(small.padding_x()),
            input_padding_x: density.space(12.0),
            input_padding_y: density.space(8.0),
            card_padding: density.space(16.0),
            control_radius: radius,
            card_radius: radius + 2.0,
            border_width: 1.0,
            ring_width: 2.0,
        }
    }

    /// A text field's `min-height` in GTK and Qt, which leave its padding and
    /// border out of that.
    pub(crate) fn entry_height(&self) -> f32 {
        (self.control_height - 2.0 * (self.input_padding_y + self.border_width)).max(0.0)
    }
}

/// Font families and sizes, most preferred family first.
#[derive(Clone, Debug, PartialEq)]
pub struct Fonts {
    /// Proportional families, ending with a generic CSS family.
    pub proportional: Vec<String>,
    /// Weight of the first proportional family, for example 300 for light.
    pub weight: u16,
    /// Monospace families, ending with a generic CSS family.
    pub monospace: Vec<String>,
    /// Body text size, in pixels.
    pub body_size: f32,
    /// Small text size, in pixels.
    pub small_size: f32,
    /// Monospace text size, in pixels.
    pub monospace_size: f32,
}

impl Fonts {
    /// The theme's families, then an emoji font and a generic CSS family
    /// for what those lack.
    #[must_use]
    pub fn of(fonts: &ThemeFonts) -> Self {
        let families = |family: &str, generic: &str| {
            [family, "Noto Emoji", generic].map(str::to_owned).to_vec()
        };
        Self {
            proportional: families(&fonts.sans, "sans-serif"),
            weight: fonts.sans_weight,
            monospace: families(&fonts.monospace, "monospace"),
            body_size: fonts.size,
            small_size: fonts.small_size,
            monospace_size: fonts.monospace_size,
        }
    }
}
