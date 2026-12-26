//! Runtime clients: programs the compositor starts on a private connection.
//!
//! GPUI draws only into windows it opens itself, as an ordinary Wayland
//! client, and does not speak wlr-layer-shell. A desktop that wants its panel
//! or launcher drawn with GPUI still needs those windows placed like a panel
//! or an overlay, and kept out of the tiling. So the compositor starts such a
//! program itself: it creates a socket pair, keeps one end as a Wayland
//! client, and hands the other to the child as `WAYLAND_SOCKET`, which
//! libwayland (and so GPUI) connects to before `WAYLAND_DISPLAY`. Every
//! toplevel arriving on that connection gets the [`Role`] it was started
//! with. Nothing a client says can give it a role: an ordinary client on the
//! public socket is always an app window.
//!
//! The child also gets `MCSAPI_ROLE` (`app`, `panel` or `overlay`), so one
//! program can serve several roles and a panel can draw no title bar.

use std::time::{Duration, Instant};

mod exit;
mod reserved;
mod role;

pub use exit::AfterExit;
pub use reserved::Reserved;
pub use role::{Edge, Role};

/// A program the compositor starts with a [`Role`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeClient {
    /// Program and arguments.
    pub argv: Vec<String>,
    /// What its windows are.
    pub role: Role,
    /// Start it again when it exits, as a panel should. A client that exits
    /// within [`RuntimeClient::MIN_UPTIME`] of starting is not restarted, so
    /// one that crashes on start does not loop.
    pub restart: bool,
    /// End the compositor when it exits, for a client that is the whole
    /// session: a login screen or an installer, which have no shell around
    /// them to say they are done. Not with [`RuntimeClient::restart`].
    pub ends_session: bool,
}

impl RuntimeClient {
    /// How long a client must have run to be restarted.
    pub const MIN_UPTIME: Duration = Duration::from_secs(2);

    /// Runs `argv` with `role`, once.
    pub fn new(argv: impl IntoIterator<Item = impl Into<String>>, role: Role) -> Self {
        Self {
            argv: argv.into_iter().map(Into::into).collect(),
            role,
            restart: false,
            ends_session: false,
        }
    }

    /// Sets whether it is started again when it exits.
    #[must_use]
    pub fn restart(mut self, restart: bool) -> Self {
        self.restart = restart;
        self
    }

    /// Whether a client started at `started` and exited at `now` comes back.
    #[must_use]
    pub fn restarts_after(&self, started: Instant, now: Instant) -> bool {
        self.restart && now.duration_since(started) >= Self::MIN_UPTIME
    }
}

#[cfg(test)]
mod tests {
    use mcsapi::Geometry;

    use super::*;

    #[test]
    fn panels_sit_on_their_edge_and_reserve_it() {
        let top = Role::Panel {
            edge: Edge::Top,
            size: 32,
            keyboard: false,
        };
        let right = Role::Panel {
            edge: Edge::Right,
            size: 48,
            keyboard: true,
        };
        assert_eq!(
            top.geometry((1280, 800)),
            Some(Geometry::new((0, 0).into(), (1280, 32).into()))
        );
        assert_eq!(
            right.geometry((1280, 800)),
            Some(Geometry::new((1232, 0).into(), (48, 800).into()))
        );
        assert_eq!(
            Role::Overlay.geometry((1280, 800)),
            Some(Geometry::new((0, 0).into(), (1280, 800).into()))
        );
        assert_eq!(Role::App.geometry((1280, 800)), None);

        let reserved = crate::Reserved::of([top, right, Role::Overlay, Role::App, top]);
        assert_eq!(
            reserved,
            crate::Reserved {
                top: 64,
                right: 48,
                ..crate::Reserved::default()
            }
        );
        let bounds = Geometry::new((0, 0).into(), (1280, 800).into());
        assert_eq!(
            reserved.shrink(bounds),
            Geometry::new((0, 64).into(), (1232, 736).into())
        );
    }

    #[test]
    fn a_panel_never_outgrows_the_output() {
        let huge = Role::Panel {
            edge: Edge::Bottom,
            size: 5000,
            keyboard: false,
        };
        assert_eq!(
            huge.geometry((640, 480)),
            Some(Geometry::new((0, 0).into(), (640, 480).into()))
        );
    }

    #[test]
    fn crash_loops_are_not_restarted() {
        let client = RuntimeClient::new(["panel"], Role::Overlay).restart(true);
        let start = Instant::now();
        assert!(!client.restarts_after(start, start + Duration::from_millis(500)));
        assert!(client.restarts_after(start, start + Duration::from_secs(3)));
        assert!(
            !RuntimeClient::new(["x"], Role::App)
                .restarts_after(start, start + Duration::from_secs(9))
        );
    }
}
