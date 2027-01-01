//! Drawing Chinese characters in the shapes of the reader's language.
//!
//! GPUI chooses them by the system's language, but takes Japanese and Korean
//! for Simplified Chinese when the language names a country (`ja_JP`), and
//! never notices a change.

use gpui::{App, FontFallbacks, Global, Styled};
use mcsapi_ui::theme::HanShapes;

/// The installed fonts with the shapes wanted, put before GPUI's choice.
pub struct HanFonts(Option<FontFallbacks>);

impl Global for HanFonts {}

impl HanFonts {
    /// Looks for the fonts with `shapes`, and redraws with them. An app
    /// calls this when it starts and when its language changes.
    pub fn install(shapes: Option<HanShapes>, cx: &mut App) {
        let fonts = shapes
            .map(|shapes| shapes.among(cx.text_system().all_font_names()))
            .filter(|fonts| !fonts.is_empty());
        cx.set_global(Self(fonts.map(FontFallbacks::from_fonts)));
        cx.refresh_windows();
    }

    /// Has `element` and its children draw Chinese characters in the shapes
    /// installed.
    #[must_use]
    pub fn apply<E: Styled>(mut element: E, cx: &App) -> E {
        if let Some(Self(fonts)) = cx.try_global() {
            element.text_style().font_fallbacks.clone_from(fonts);
        }
        element
    }
}
