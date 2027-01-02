//! How much of a display a window takes.

/// How much of its display a window was given.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Extent {
    /// As much as its tile or its own size takes.
    #[default]
    Usual,
    /// All that the bars leave.
    Maximized,
    /// Everything. The host draws nothing that such a window hides, so the
    /// shell paints its frame black: the client may be smaller than it, or
    /// let what is behind show through.
    Fullscreen,
}
