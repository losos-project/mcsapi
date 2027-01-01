//! shadcn's typography styles, as styled text containers.

use gpui::{Div, FontWeight, Hsla, ParentElement, SharedString, Styled, div, px};

use crate::{Measure, Tokens};

fn styled(text: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    div()
        .text_size(Measure::text(size))
        .text_color(color)
        .child(text.into())
}

/// Page title (`h1`).
pub fn h1(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 36.0, tokens.foreground).font_weight(FontWeight::EXTRA_BOLD)
}

/// Section title (`h2`).
pub fn h2(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 30.0, tokens.foreground).font_weight(FontWeight::SEMIBOLD)
}

/// Subsection title (`h3`).
pub fn h3(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 24.0, tokens.foreground).font_weight(FontWeight::SEMIBOLD)
}

/// Minor heading (`h4`).
pub fn h4(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 20.0, tokens.foreground).font_weight(FontWeight::SEMIBOLD)
}

/// Body paragraph.
pub fn p(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 16.0, tokens.foreground)
}

/// Larger introductory paragraph.
pub fn lead(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 20.0, tokens.foreground)
}

/// Slightly larger emphasized text.
pub fn large(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 18.0, tokens.foreground).font_weight(FontWeight::SEMIBOLD)
}

/// Fine print.
pub fn small(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 14.0, tokens.foreground).font_weight(FontWeight::MEDIUM)
}

/// Gray text, for what an app says about itself and for nothing else a
/// person has to read.
pub fn muted(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 14.0, tokens.muted_foreground)
}

/// Inline code on a muted background.
pub fn inline_code(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 14.0, tokens.foreground)
        .flex_none()
        .font_family("monospace")
        .px(Measure::space(4.0))
        .rounded(px(4.0))
        .bg(tokens.muted)
}

/// Italic quotation; wrap it in [`blockquote`](super::blockquote) for the rule.
pub fn blockquote(tokens: &Tokens, text: impl Into<SharedString>) -> Div {
    styled(text, 16.0, tokens.foreground).italic()
}
