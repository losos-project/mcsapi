//! Naming a section of the documentation.

use std::{borrow::Cow, fmt};

/// A section of the desktop's documentation: a page, and optionally a
/// heading on it.
///
/// Pages are named as the documentation's source files are, without `.md`
/// (`users` for `docs/users.md`), and headings by their anchor, the
/// heading in lower case with spaces as dashes (`switch-user` for
/// "## Switch user"): the names the published site and its offline copy
/// both use.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DocLink {
    pub(super) page: Cow<'static, str>,
    section: Option<Cow<'static, str>>,
}

impl DocLink {
    /// The URL scheme a diagnostic's `url` uses to name a section:
    /// `docs:page` or `docs:page#section`.
    pub const SCHEME: &'static str = "docs:";

    /// The top of `page`.
    pub fn new(page: impl Into<Cow<'static, str>>) -> Self {
        Self {
            page: page.into(),
            section: None,
        }
    }

    /// The heading `section` on this page.
    #[must_use]
    pub fn section(mut self, section: impl Into<Cow<'static, str>>) -> Self {
        self.section = Some(section.into());
        self
    }

    /// Reads `docs:page` or `docs:page#section`. Anything else, including a
    /// web URL a diagnostic links to instead, is not a section.
    pub fn parse(url: &str) -> Option<Self> {
        let rest = url.strip_prefix(Self::SCHEME)?;
        let (page, section) = match rest.split_once('#') {
            Some((page, section)) => (page, Some(section)),
            None => (rest, None),
        };
        if !is_name(page) || !section.is_none_or(is_name) {
            return None;
        }
        Some(Self {
            page: Cow::Owned(page.to_owned()),
            section: section.map(|s| Cow::Owned(s.to_owned())),
        })
    }

    /// The page.
    #[must_use]
    pub fn page(&self) -> &str {
        &self.page
    }

    /// The heading on the page, if one is named.
    #[must_use]
    pub fn heading(&self) -> Option<&str> {
        self.section.as_deref()
    }
}

impl fmt::Display for DocLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", Self::SCHEME, self.page)?;
        if let Some(section) = &self.section {
            write!(f, "#{section}")?;
        }
        Ok(())
    }
}

/// Whether `name` can be a page or heading name. Both become path
/// components of the offline copy, so nothing that could leave its
/// directory, and nothing a URL would need to escape beyond letters.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_docs_urls_only() {
        assert_eq!(DocLink::parse("docs:users"), Some(DocLink::new("users")));
        assert_eq!(
            DocLink::parse("docs:users#switch-user"),
            Some(DocLink::new("users").section("switch-user"))
        );
        assert_eq!(DocLink::parse("https://example.org/users"), None);
        assert_eq!(DocLink::parse("docs:../etc/passwd"), None);
        assert_eq!(DocLink::parse("docs:a/b"), None);
        assert_eq!(DocLink::parse("docs:"), None);
        assert_eq!(DocLink::parse("docs:users#"), None);
    }
}
