//! What happens when a runtime client exits.

use std::time::Instant;

use tracing::warn;

use super::RuntimeClient;

/// What the compositor does when a [`RuntimeClient`] exits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AfterExit {
    /// Nothing: the client is gone.
    Nothing,
    /// Start it again.
    Restart,
    /// End the compositor.
    EndSession,
}

impl RuntimeClient {
    /// Sets whether the compositor ends when it exits.
    #[must_use]
    pub fn ends_session(mut self, ends_session: bool) -> Self {
        self.ends_session = ends_session;
        self
    }

    /// What follows from a client started at `started` exiting at `now`.
    pub fn after_exit(&self, started: Instant, now: Instant) -> AfterExit {
        if self.ends_session {
            AfterExit::EndSession
        } else if self.restarts_after(started, now) {
            AfterExit::Restart
        } else {
            if self.restart {
                warn!(
                    argv = ?self.argv,
                    within = ?RuntimeClient::MIN_UPTIME,
                    "exited soon after starting; not restarting it"
                );
            }
            AfterExit::Nothing
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::Role;

    #[test]
    fn a_whole_session_client_ends_the_compositor() {
        let start = Instant::now();
        let soon = start + Duration::from_millis(100);
        let login = RuntimeClient::new(["greeter"], Role::Overlay).ends_session(true);
        assert_eq!(login.after_exit(start, soon), AfterExit::EndSession);
        let panel = RuntimeClient::new(["panel"], Role::Overlay).restart(true);
        assert_eq!(panel.after_exit(start, soon), AfterExit::Nothing);
        assert_eq!(
            panel.after_exit(start, start + Duration::from_secs(3)),
            AfterExit::Restart
        );
    }
}
