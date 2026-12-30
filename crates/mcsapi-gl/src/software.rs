//! Telling Mesa to draw on the processor.
//!
//! There are three switches for that and no function: GBM's makes it allocate
//! the buffers of the screen as dumb buffers, EGL then runs on llvmpipe, and
//! Vulkan's loader takes no other driver than Mesa's lavapipe. All are
//! variables of the environment, which they read when they load.

use std::ffi::{CStr, OsString};

/// The variables, and what turns each on.
const SWITCHES: [(&str, &str); 3] = [
    ("GBM_ALWAYS_SOFTWARE", "1"),
    ("LIBGL_ALWAYS_SOFTWARE", "1"),
    ("VK_LOADER_DRIVERS_SELECT", "lvp_icd*"),
];

/// The environment cannot be changed here while other threads run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "only glibc 2.41 or newer can change the environment while threads run; \
     start with GBM_ALWAYS_SOFTWARE=1, LIBGL_ALWAYS_SOFTWARE=1 and \
     VK_LOADER_DRIVERS_SELECT=lvp_icd* to draw in software"
)]
pub struct NotSafeHere;

/// What the switches were, put back when this goes.
struct Before([(&'static str, Option<OsString>); 3]);

impl Drop for Before {
    fn drop(&mut self) {
        for (name, value) in &self.0 {
            // SAFETY: as in `in_software`, which checked it.
            unsafe {
                match value {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
    }
}

/// Runs `open`, which loads Mesa's drivers, with Mesa told to draw in
/// software. The switches are for this one load and are put back after it, so
/// programs started later choose their own drivers.
/// # Errors
/// When the switches are not set yet and the C library is too old to set them.
pub fn in_software<T>(open: impl FnOnce() -> T) -> Result<T, NotSafeHere> {
    let before = SWITCHES.map(|(name, _)| (name, std::env::var_os(name)));
    let on = SWITCHES.map(|(name, on)| (name, Some(OsString::from(on))));
    if before == on {
        return Ok(open());
    }
    if !environment_is_safe() {
        return Err(NotSafeHere);
    }
    let _before = Before(before);
    for (name, on) in SWITCHES {
        // SAFETY: Rust's own readers and writers take turns. A C library that
        // `environment_is_safe` accepts lets any thread read meanwhile.
        unsafe { std::env::set_var(name, on) };
    }
    Ok(open())
}

/// Whether the environment may change while another thread reads it in C.
///
/// Since 2.41 glibc never frees or reuses the array of variables, and reads
/// and writes it atomically, so `getenv` finds an old value or a new one.
fn environment_is_safe() -> bool {
    glibc_version().is_some_and(|version| version >= (2, 41))
}

#[cfg(target_env = "gnu")]
fn glibc_version() -> Option<(u32, u32)> {
    // SAFETY: it returns a string of the library's own that ends in a zero.
    let version = unsafe { CStr::from_ptr(libc::gnu_get_libc_version()) };
    parse(version)
}

#[cfg(not(target_env = "gnu"))]
fn glibc_version() -> Option<(u32, u32)> {
    None
}

/// The two numbers of a version such as `2.41` or `2.41.9000`.
#[cfg_attr(not(target_env = "gnu"), expect(dead_code, reason = "no glibc to ask"))]
fn parse(version: &CStr) -> Option<(u32, u32)> {
    let mut numbers = version.to_str().ok()?.split('.').map(str::parse);
    Some((numbers.next()?.ok()?, numbers.next()?.ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_their_numbers() {
        assert_eq!(parse(c"2.41"), Some((2, 41)));
        assert_eq!(parse(c"2.41.9000"), Some((2, 41)));
        assert!(parse(c"2.9") < parse(c"2.41"));
        assert_eq!(parse(c""), None);
        assert_eq!(parse(c"2"), None);
    }

    #[test]
    fn the_switches_are_on_inside_and_put_back() {
        let now = || SWITCHES.map(|(name, _)| std::env::var_os(name));
        let before = now();
        let inside = in_software(now);
        assert_eq!(now(), before);
        match inside {
            Ok(inside) => assert_eq!(inside, SWITCHES.map(|(_, on)| Some(on.into()))),
            Err(NotSafeHere) => assert!(!environment_is_safe()),
        }
    }
}
