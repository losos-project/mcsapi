//! What an app is: its identifier and its manifest.

use std::fmt;

/// A stable, reverse-DNS style app identifier such as `org.example.hello`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AppId(Box<str>);

impl AppId {
    /// Creates an identifier from ASCII letters, digits, `.`, `-`, and `_`.
    ///
    /// Returns `None` for an empty identifier, one with other characters, or
    /// one that starts or ends with `.` or contains `..`.
    #[must_use]
    pub fn new(id: &str) -> Option<Self> {
        let valid = !id.is_empty()
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            && !id.starts_with('.')
            && !id.ends_with('.')
            && !id.contains("..");
        valid.then(|| Self(id.into()))
    }

    /// Returns the identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Describes an installable app.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Manifest {
    /// The app's identifier.
    pub id: AppId,
    /// Human-readable name.
    pub name: String,
}

impl Manifest {
    /// Creates a manifest.
    pub fn new(id: AppId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }
}
