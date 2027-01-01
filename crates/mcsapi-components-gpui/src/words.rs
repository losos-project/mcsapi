//! The text that the components bring themselves, in the language of the app.
//!
//! The app says which language that is with `rust_i18n::set_locale`, as it does
//! for its own text. The English text here is what a translation in `locales/`
//! is looked up by, and what shows without one.

use std::{borrow::Cow, fmt::Display};

rust_i18n::i18n!("locales");

/// The components' own text.
pub(crate) struct Words;

impl Words {
    /// `english` in the language of the app, or as it is without a translation.
    pub(crate) fn of(english: &'static str) -> &'static str {
        Self::in_language(&rust_i18n::locale(), english)
    }

    /// The same, with a value for each `%{name}`.
    pub(crate) fn filled(english: &'static str, values: &[(&str, &dyn Display)]) -> String {
        let names: Vec<&str> = values.iter().map(|(name, _)| *name).collect();
        let values: Vec<String> = values.iter().map(|(_, value)| value.to_string()).collect();
        rust_i18n::replace_patterns(Self::of(english), &names, &values)
    }

    fn in_language(language: &str, english: &'static str) -> &'static str {
        match _rust_i18n_try_translate(language, english) {
            Some(Cow::Borrowed(text)) => text,
            // Only translations loaded while running are owned, and there are none.
            Some(Cow::Owned(_)) | None => english,
        }
    }
}

/// The text in the language of the app, with a value for each `%{name}`.
macro_rules! t {
    ($english:literal) => {
        $crate::words::Words::of($english)
    };
    ($english:literal, $($name:ident),+) => {
        $crate::words::Words::filled($english, &[$((stringify!($name), &$name)),+])
    };
}

pub(crate) use t;

#[cfg(test)]
mod tests {
    use super::Words;

    #[test]
    fn text_is_english_until_it_is_translated() {
        let address = "%{address}";
        assert_eq!(t!("More at %{address}", address), "More at %{address}");
        assert_eq!(Words::in_language("sk-SK", "Cancel"), "Zrušiť");
        assert_eq!(Words::in_language("en-GB", "Cancel"), "Cancel");
    }
}
