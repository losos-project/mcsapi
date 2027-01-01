//! Cards, alerts, avatars, typography, and loading states.

use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};

use ui::LabelCommon as _;

use crate::{Measure, Tokens};

mod card;
mod empty;
mod error_alert;
mod loading;
pub mod typography;

pub use card::Card;
pub use empty::Empty;
pub use error_alert::ErrorAlert;
pub use loading::{Progress, Skeleton, Spinner};

/// shadcn's Separator: a one-pixel rule.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Separator {
    vertical: bool,
}

impl Separator {
    /// A rule across the full width.
    pub fn horizontal() -> Self {
        Self { vertical: false }
    }

    /// A rule down the full height.
    pub fn vertical() -> Self {
        Self { vertical: true }
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::tokens::ensure_installed(cx);
        if self.vertical {
            ui::Divider::vertical()
        } else {
            ui::Divider::horizontal()
        }
    }
}

/// shadcn's Label: the caption of a form control.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Label(SharedString);

impl Label {
    /// A label showing `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::tokens::ensure_installed(cx);
        ui::Label::new(self.0).weight(FontWeight::MEDIUM)
    }
}

/// shadcn's Avatar, showing initials as the fallback content.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Avatar {
    initials: SharedString,
    size: f32,
}

impl Avatar {
    /// An avatar for `name`, showing up to two initials.
    pub fn new(name: &str) -> Self {
        let initials: String = name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect();
        Self {
            initials: initials.into(),
            size: 40.0,
        }
    }

    /// Sets the diameter in pixels (default 40).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        div()
            .flex_none()
            .size(px(self.size))
            .rounded_full()
            .bg(t.muted)
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(self.size * 0.4))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.foreground)
            .child(self.initials)
    }
}

/// shadcn's `AspectRatio`: children sized to a fixed width-to-height ratio.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct AspectRatio {
    ratio: f32,
    width: f32,
    children: Vec<AnyElement>,
}

impl AspectRatio {
    /// A box `ratio` times as wide as it is tall, 240 pixels wide.
    pub fn new(ratio: f32) -> Self {
        Self {
            ratio,
            width: 240.0,
            children: Vec::new(),
        }
    }

    /// Sets the width in pixels; the height follows from the ratio.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl ParentElement for AspectRatio {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AspectRatio {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex_none()
            .w(px(self.width))
            .h(px(self.width / self.ratio.max(f32::EPSILON)))
            .children(self.children)
    }
}

/// shadcn's blockquote: a left rule beside `content`.
pub fn blockquote(tokens: &Tokens, content: impl IntoElement) -> Div {
    div()
        .border_l_2()
        .border_color(tokens.border)
        .pl(Measure::space(24.0))
        .child(content)
}
