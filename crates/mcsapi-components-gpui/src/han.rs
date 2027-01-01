//! Which shapes Chinese characters are drawn in.
//!
//! Chinese, Japanese and Korean write many of the same characters, each in
//! shapes of its own, and a font draws one language's. GPUI chooses by the
//! system's language, but takes Japanese and Korean for Simplified Chinese
//! when the language names a country (`ja_JP`), and never notices a change.

use gpui::{App, FontFallbacks, Global, Styled};

/// The language whose shapes Chinese characters are drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HanShapes {
    /// Japanese kanji.
    Japanese,
    /// Korean hanja.
    Korean,
    /// Simplified Chinese, of mainland China and Singapore.
    Simplified,
    /// Traditional Chinese as Taiwan writes it.
    Taiwan,
    /// Traditional Chinese as Hong Kong and Macau write it.
    HongKong,
}

/// The installed fonts with the shapes [`HanShapes::install`] was asked for.
struct HanFonts(Option<FontFallbacks>);

impl Global for HanFonts {}

impl HanShapes {
    /// The shapes for a locale such as `ja`, `ja_JP.UTF-8` or `zh-Hant-TW`.
    /// None for a language written in other letters, where GPUI decides.
    #[must_use]
    pub fn of(locale: &str) -> Option<Self> {
        let plain = locale.split(['.', '@']).next().unwrap_or_default();
        let mut parts = plain.split(['_', '-']);
        match parts.next()? {
            "ja" => Some(Self::Japanese),
            "ko" => Some(Self::Korean),
            "zh" => Some(parts.fold(Self::Simplified, |shapes, part| match part {
                "HK" | "MO" => Self::HongKong,
                "TW" => Self::Taiwan,
                "Hant" if shapes == Self::Simplified => Self::Taiwan,
                _ => shapes,
            })),
            _ => None,
        }
    }

    /// What the name of a font with these shapes ends in.
    fn suffix(self) -> &'static str {
        match self {
            Self::Japanese => " JP",
            Self::Korean => " KR",
            Self::Simplified => " SC",
            Self::Taiwan => " TC",
            Self::HongKong => " HK",
        }
    }

    /// The sans-serif fonts with these shapes among `installed`.
    fn among(self, installed: Vec<String>) -> Option<FontFallbacks> {
        let fonts: Vec<String> = installed
            .into_iter()
            .filter(|name| name.ends_with(self.suffix()))
            .filter(|name| name.contains("Sans") && !name.contains("Mono"))
            .collect();
        (!fonts.is_empty()).then(|| FontFallbacks::from_fonts(fonts))
    }

    /// Looks for the fonts readers of `locale` need, and redraws with them.
    /// An app calls this when it starts and when its language changes.
    pub fn install(locale: &str, cx: &mut App) {
        let fonts =
            Self::of(locale).and_then(|shapes| shapes.among(cx.text_system().all_font_names()));
        cx.set_global(HanFonts(fonts));
        cx.refresh_windows();
    }

    /// Has `element` and its children draw Chinese characters in the shapes
    /// installed.
    #[must_use]
    pub fn apply<E: Styled>(mut element: E, cx: &App) -> E {
        if let Some(HanFonts(fonts)) = cx.try_global() {
            element.text_style().font_fallbacks.clone_from(fonts);
        }
        element
    }
}

#[cfg(test)]
mod tests {
    use super::HanShapes;

    #[test]
    fn a_locale_says_whose_shapes() {
        for (locale, shapes) in [
            ("ja", Some(HanShapes::Japanese)),
            ("ja_JP.UTF-8", Some(HanShapes::Japanese)),
            ("ko-KR", Some(HanShapes::Korean)),
            ("zh_CN.UTF-8", Some(HanShapes::Simplified)),
            ("zh-Hant", Some(HanShapes::Taiwan)),
            ("zh_TW.UTF-8", Some(HanShapes::Taiwan)),
            ("zh-Hant-HK", Some(HanShapes::HongKong)),
            ("sk_SK.UTF-8", None),
            ("", None),
        ] {
            assert_eq!(HanShapes::of(locale), shapes, "{locale}");
        }
    }

    #[test]
    fn only_sans_serif_fonts_with_the_shapes_are_taken() {
        let installed = [
            "Inter",
            "Noto Sans CJK JP",
            "Noto Sans CJK KR",
            "Noto Sans Mono CJK JP",
            "Noto Serif CJK JP",
        ];
        let fonts = |shapes: HanShapes| {
            shapes
                .among(installed.map(str::to_owned).to_vec())
                .map(|fonts| fonts.fallback_list().to_vec())
        };
        assert_eq!(
            fonts(HanShapes::Japanese),
            Some(vec!["Noto Sans CJK JP".to_owned()])
        );
        assert_eq!(fonts(HanShapes::Taiwan), None);
    }
}
