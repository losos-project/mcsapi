//! Finding a section of the documentation and opening it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::DocLink;

/// Where the documentation is: a copy on this machine, the published site,
/// or both.
///
/// The offline copy is a directory with `sections/<page>.html` and
/// `sections/<page>/<heading>.html` for every page and heading, each a
/// redirect into the site itself. Plain files, so `xdg-open` opens them as
/// it would any page, while a `#heading` on a `file://` URL is lost on the
/// way to the browser.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Docs {
    local: Option<PathBuf>,
    online: Option<String>,
}

impl Docs {
    /// The variable naming the offline copy's directory.
    pub const LOCAL_VAR: &'static str = "MCSAPI_DOCS_DIR";
    /// The variable naming the published site's address.
    pub const ONLINE_VAR: &'static str = "MCSAPI_DOCS_URL";

    /// The documentation the OS names in [`Self::LOCAL_VAR`] and
    /// [`Self::ONLINE_VAR`]. With neither set there is none, and errors
    /// have no "Learn more".
    pub fn from_env() -> Self {
        let var = |name| std::env::var(name).ok().filter(|v| !v.is_empty());
        Self::new(
            var(Self::LOCAL_VAR).map(PathBuf::from),
            var(Self::ONLINE_VAR),
        )
    }

    /// An offline copy in `local`, the published site at `online`.
    #[must_use]
    pub fn new(local: Option<PathBuf>, online: Option<String>) -> Self {
        Self {
            local,
            online: online.map(|url| url.trim_end_matches('/').to_owned()),
        }
    }

    /// Whether there is no documentation at all, offline or online.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.local.is_none() && self.online.is_none()
    }

    /// The address of `link`: in the offline copy when it has the page,
    /// on the published site otherwise, and `None` without either.
    ///
    /// A heading the offline copy lacks, because the page was rewritten
    /// since the error named it, falls back to the top of the page.
    #[must_use]
    pub fn url(&self, link: &DocLink) -> Option<String> {
        self.local_url(link).or_else(|| self.online_url(link))
    }

    fn local_url(&self, link: &DocLink) -> Option<String> {
        let sections = self.local.as_deref()?.join("sections");
        let page = sections.join(format!("{}.html", link.page));
        let heading = link
            .heading()
            .map(|h| sections.join(&*link.page).join(format!("{h}.html")));
        heading
            .filter(|path| path.is_file())
            .or_else(|| page.is_file().then_some(page))
            .map(|path| file_url(&path))
    }

    /// The address of `link` on the published site, whatever the offline
    /// copy has: the one to give a person who will read it on another
    /// device.
    #[must_use]
    pub fn online_url(&self, link: &DocLink) -> Option<String> {
        let base = self.online.as_deref()?;
        // The index page is the site's root.
        let page = if link.page == "index" { "" } else { &link.page };
        Some(match link.heading() {
            Some(heading) => format!("{base}/{page}#{heading}"),
            None => format!("{base}/{page}"),
        })
    }

    /// Opens `link` in the default browser with `xdg-open`, without waiting
    /// for it. `Ok(false)` when there is no documentation to open.
    ///
    /// # Errors
    /// When `xdg-open` cannot be started.
    pub fn open(&self, link: &DocLink) -> std::io::Result<bool> {
        let Some(url) = self.url(link) else {
            return Ok(false);
        };
        std::process::Command::new("xdg-open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .spawn()
            // xdg-open hands the page over and exits; reap it so it does
            // not linger as a zombie for the app's lifetime.
            .map(|mut child| {
                std::thread::spawn(move || child.wait());
                true
            })
    }
}

/// `path` as a `file://` URL, escaping what a URL path cannot hold.
fn file_url(path: &Path) -> String {
    let mut url = String::from("file://");
    for byte in path.as_os_str().as_encoded_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                url.push(char::from(*byte));
            }
            _ => {
                // Writing into a String cannot fail.
                let _ = write!(url, "%{byte:02X}");
            }
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_urls_follow_the_site() {
        let docs = Docs::new(None, Some("https://example.org/site/".into()));
        assert_eq!(
            docs.url(&DocLink::new("users").section("switch-user"))
                .as_deref(),
            Some("https://example.org/site/users#switch-user")
        );
        assert_eq!(
            docs.url(&DocLink::new("index")).as_deref(),
            Some("https://example.org/site/")
        );
        assert_eq!(Docs::default().url(&DocLink::new("users")), None);
    }

    #[test]
    fn offline_copy_comes_first_and_falls_back_to_the_page() {
        let dir = std::env::temp_dir().join(format!("mcsapi-docs-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sections/users")).unwrap();
        std::fs::write(dir.join("sections/users.html"), "").unwrap();
        std::fs::write(dir.join("sections/users/switch-user.html"), "").unwrap();
        let docs = Docs::new(Some(dir.clone()), Some("https://example.org".into()));

        let section = docs
            .url(&DocLink::new("users").section("switch-user"))
            .unwrap();
        assert!(
            section.starts_with("file://") && section.ends_with("/sections/users/switch-user.html")
        );
        let gone = docs.url(&DocLink::new("users").section("renamed")).unwrap();
        assert!(gone.ends_with("/sections/users.html"));
        // A page the copy does not have yet is read online.
        assert_eq!(
            docs.url(&DocLink::new("newer")).as_deref(),
            Some("https://example.org/newer")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn file_urls_escape_spaces() {
        assert_eq!(file_url(Path::new("/a b/c.html")), "file:///a%20b/c.html");
    }
}
