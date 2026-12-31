//! The person taking the pointer and the keyboard over from the agent, and
//! handing them back by resting.

use std::time::{Duration, Instant};

use mcsapi_canvas::Pos2;

use super::super::Host;
use mcsapi_shell::{Command, Shell};

/// Who has the pointer and the keyboard while Enhanced Assistance runs.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::host) struct Takeover {
    /// When the person last did something, while they have them.
    since: Option<Instant>,
    /// Where their pointer is.
    at: Pos2,
    /// Where it last rested, and when it last moved.
    rested: Pos2,
    moved: Option<Instant>,
}

impl Takeover {
    /// How long the person does nothing before the agent goes on.
    const REST: Duration = Duration::from_millis(1500);
    /// How far the pointer goes, in logical pixels, before that is the
    /// person's doing and not a knock against the desk.
    const KNOCK: f32 = 8.0;

    /// The agent has them, and the person's pointer is at `at`.
    pub(super) fn starting(at: Pos2) -> Self {
        Self {
            at,
            rested: at,
            ..Self::default()
        }
    }

    /// Whether the person has them.
    pub(in crate::host) const fn is_on(&self) -> bool {
        self.since.is_some()
    }

    /// The person did something. Whether that took them from the agent.
    fn acts(&mut self, now: Instant) -> bool {
        self.since.replace(now).is_none()
    }

    /// The person moved their pointer to `pos`. Whether that took them.
    fn moves(&mut self, pos: Pos2, now: Instant) -> bool {
        if self.moved.is_none_or(|last| Self::rest(last, now)) {
            self.rested = self.at;
        }
        self.at = pos;
        self.moved = Some(now);
        let meant = self.is_on() || (pos - self.rested).length() > Self::KNOCK;
        meant && self.acts(now)
    }

    /// Whether the person has just rested long enough to hand them back.
    fn rests(&mut self, now: Instant) -> bool {
        let over = self.since.is_some_and(|last| Self::rest(last, now));
        if over {
            self.since = None;
        }
        over
    }

    fn rest(last: Instant, now: Instant) -> bool {
        now.saturating_duration_since(last) >= Self::REST
    }
}

impl<S: Shell> Host<S> {
    /// What comes next is the person's. The agent may have moved the pointer
    /// since: theirs is where they left it.
    pub(in crate::host) fn person_input(&mut self) {
        if self.routing.synthetic && self.enhanced_assistance.active {
            self.pointer = self.routing.human_pointer;
        }
        self.set_synthetic(false);
    }

    /// The person moved their pointer to `pos`, outside the overlay.
    pub(super) fn person_moved(&mut self, pos: Pos2) {
        if self.enhanced_assistance.takeover.moves(pos, Instant::now()) {
            self.taken_over();
        }
    }

    /// The person clicked, scrolled or typed, outside the overlay.
    pub(super) fn person_acts(&mut self) {
        if self.enhanced_assistance.takeover.acts(Instant::now()) {
            self.taken_over();
        }
    }

    /// Something was scrolled, by the agent or by the person.
    pub(in crate::host) fn enhanced_assistance_scrolled(&mut self) {
        let theirs = self.enhanced_assistance.active && !self.routing.synthetic;
        if theirs
            && !self
                .enhanced_assistance
                .hit_regions
                .contains(self.canvas_pos())
        {
            self.person_acts();
        }
    }

    /// Hands the pointer and the keyboard back once the person has rested.
    pub(in crate::host) fn enhanced_assistance_rested(&mut self, now: Instant) {
        if self.enhanced_assistance.takeover.rests(now) {
            self.shell.enhanced_assistance_taken_over(false);
            self.run_commands();
        }
    }

    fn taken_over(&mut self) {
        self.drop_agent_input();
        self.shell.enhanced_assistance_taken_over(true);
        self.run_commands();
    }

    /// Forgets what the agent asked to click and type and has not yet.
    pub(super) fn drop_agent_input(&mut self) {
        self.agent
            .queue
            .retain(|command| !matches!(command, Command::Input(_) | Command::Act { .. }));
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use mcsapi_canvas::Pos2;

    use super::Takeover;

    #[test]
    fn a_knock_is_not_a_takeover_and_a_move_is() {
        let start = Instant::now();
        let later = |ms| start + Duration::from_millis(ms);
        let mut takeover = Takeover::starting(Pos2::new(100.0, 100.0));
        assert!(!takeover.moves(Pos2::new(104.0, 100.0), later(0)));
        assert!(!takeover.moves(Pos2::new(100.0, 100.0), later(10)));
        // The desk again, much later: it adds nothing up.
        assert!(!takeover.moves(Pos2::new(94.0, 100.0), later(3000)));
        assert!(!takeover.is_on());
        assert!(
            takeover.moves(Pos2::new(300.0, 100.0), later(3010)),
            "one jump"
        );
        assert!(takeover.is_on());
        assert!(
            !takeover.moves(Pos2::new(301.0, 100.0), later(3020)),
            "only once"
        );
    }

    #[test]
    fn it_ends_after_a_rest_counted_from_the_last_thing_done() {
        let start = Instant::now();
        let later = |ms| start + Duration::from_millis(ms);
        let mut takeover = Takeover::default();
        assert!(!takeover.rests(later(9000)), "nothing to hand back");
        assert!(takeover.acts(later(0)));
        assert!(!takeover.acts(later(1000)));
        assert!(!takeover.rests(later(2000)));
        assert!(takeover.rests(later(2500)));
        assert!(!takeover.is_on());
        assert!(!takeover.rests(later(9000)), "only once");
    }
}
