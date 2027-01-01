//! Which shapes Chinese characters are drawn in.
//!
//! Chinese, Japanese and Korean write many of the same characters, each in
//! shapes of its own, and a font draws one language's.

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

    /// The shapes the session's language wants, from the variables gettext
    /// reads, in its order.
    #[must_use]
    pub fn of_session() -> Option<Self> {
        let locale = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())?;
        Self::of(locale.split(':').next().unwrap_or_default())
    }

    /// Whether the font family `name` has these shapes.
    #[must_use]
    pub fn drawn_by(self, name: &str) -> bool {
        name.ends_with(match self {
            Self::Japanese => " JP",
            Self::Korean => " KR",
            Self::Simplified => " SC",
            Self::Taiwan => " TC",
            Self::HongKong => " HK",
        })
    }

    /// The sans-serif families with these shapes among `installed`.
    #[must_use]
    pub fn among(self, installed: Vec<String>) -> Vec<String> {
        installed
            .into_iter()
            .filter(|name| self.drawn_by(name))
            .filter(|name| name.contains("Sans") && !name.contains("Mono"))
            .collect()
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
        let fonts = |shapes: HanShapes| shapes.among(installed.map(str::to_owned).to_vec());
        assert_eq!(fonts(HanShapes::Japanese), ["Noto Sans CJK JP"]);
        assert_eq!(fonts(HanShapes::Taiwan), Vec::<String>::new());
    }
}
