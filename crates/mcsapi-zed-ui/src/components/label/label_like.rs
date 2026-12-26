mod label_common;
mod preview;
mod style;

use gpui::{FontWeight, UnderlineStyle};
use smallvec::SmallVec;

use crate::prelude::*;

pub use label_common::{LabelCommon, LabelSize, LineHeightStyle};

/// A label-like element that can be used to create a custom label when
/// prebuilt labels are not sufficient. Use this sparingly, as it is
/// unconstrained and may make the UI feel less consistent.
///
/// This is also used to build the prebuilt labels.
#[derive(IntoElement)]
pub struct LabelLike {
    pub(super) base: Div,
    size: LabelSize,
    weight: Option<FontWeight>,
    line_height_style: LineHeightStyle,
    pub(crate) color: Color,
    glyphs: GlyphStyle,
    children: SmallVec<[AnyElement; 2]>,
    alpha: Option<f32>,
    single_line: bool,
    truncation: Option<Truncation>,
}

/// What a label does to its glyphs, apart from their size, weight and color.
#[derive(Clone, Copy, Default)]
struct GlyphStyle {
    italic: bool,
    underline: bool,
    strikethrough: bool,
}

/// Where the ellipsis (`…`) goes in a text that does not fit. When a label asks for more than one
/// place, the last one here counts.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Truncation {
    End,
    Start,
    Middle,
}

impl Default for LabelLike {
    fn default() -> Self {
        Self::new()
    }
}

impl LabelLike {
    /// Creates a new, fully custom label.
    /// Prefer using [`Label`] or [`HighlightedLabel`] where possible.
    #[must_use]
    pub fn new() -> Self {
        Self {
            base: div(),
            size: LabelSize::Default,
            weight: None,
            line_height_style: LineHeightStyle::default(),
            color: Color::Default,
            glyphs: GlyphStyle::default(),
            children: SmallVec::new(),
            alpha: None,
            single_line: false,
            truncation: None,
        }
    }
}

impl ParentElement for LabelLike {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LabelLike {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut color = self.color.color(cx);
        if let Some(alpha) = self.alpha {
            color.fade_out(1.0 - alpha);
        }

        self.base
            .map(|this| match self.size {
                LabelSize::Large => this.text_ui_lg(cx),
                LabelSize::Default => this.text_ui(cx),
                LabelSize::Small => this.text_ui_sm(cx),
                LabelSize::XSmall => this.text_ui_xs(cx),
                LabelSize::Custom(size) => this.text_size(size),
            })
            .when(self.line_height_style == LineHeightStyle::UiLabel, |this| {
                this.line_height(relative(1.))
            })
            .when(self.glyphs.italic, gpui::Styled::italic)
            .when(self.glyphs.underline, |mut this| {
                this.text_style().underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(cx.theme().colors().text_muted.opacity(0.4)),
                    wavy: false,
                });
                this
            })
            .when(self.glyphs.strikethrough, gpui::Styled::line_through)
            .when(self.single_line, gpui::Styled::whitespace_nowrap)
            .when_some(self.truncation, |this, truncation| {
                let this = this.min_w_0().overflow_x_hidden().whitespace_nowrap();
                match truncation {
                    Truncation::End => this.text_ellipsis(),
                    Truncation::Start => this.text_ellipsis_start(),
                    Truncation::Middle => this.text_ellipsis_middle(),
                }
            })
            .text_color(color)
            .font_weight(
                self.weight
                    .unwrap_or(theme::theme_settings(cx).ui_font(cx).weight),
            )
            .children(self.children)
    }
}
