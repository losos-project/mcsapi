//! The variants and sizes shadcn/ui gives its components, for every toolkit
//! that draws them.

/// Visual style of a button, matching shadcn's `variant` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Solid primary fill.
    #[default]
    Default,
    /// Muted fill for secondary actions.
    Secondary,
    /// Red fill for destructive actions.
    Destructive,
    /// Transparent with a border.
    Outline,
    /// Transparent until hovered.
    Ghost,
    /// Text that underlines on hover.
    Link,
}

/// Size of a button, matching shadcn's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// 32 px high.
    Sm,
    /// 36 px high.
    #[default]
    Default,
    /// 40 px high.
    Lg,
    /// A 36 px square, for a single glyph.
    Icon,
}

impl ButtonSize {
    /// Height in logical pixels.
    #[must_use]
    pub fn height(self) -> f32 {
        match self {
            Self::Sm => 32.0,
            Self::Default | Self::Icon => 36.0,
            Self::Lg => 40.0,
        }
    }

    /// Horizontal padding in logical pixels.
    #[must_use]
    pub fn padding_x(self) -> f32 {
        match self {
            Self::Sm => 12.0,
            Self::Default => 16.0,
            Self::Lg => 32.0,
            Self::Icon => 0.0,
        }
    }
}

/// Visual style of a badge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// Solid primary fill.
    #[default]
    Default,
    /// Muted fill and text, like a "soon" marker.
    Secondary,
    /// Red fill.
    Destructive,
    /// Transparent with a border.
    Outline,
}

/// Visual style of an alert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    /// Neutral callout.
    #[default]
    Default,
    /// Error callout in the destructive color.
    Destructive,
}
