//! When the next frame is due, and whether there is anything to draw.

use std::time::{Duration, Instant};

use mcsapi_nearest::Nearest as _;
use smithay::{
    output::Mode as OutputMode,
    reexports::calloop::{
        LoopHandle,
        timer::{TimeoutAction, Timer},
    },
};

#[cfg(feature = "kms")]
use super::backend::Backend;
use super::{Host, Result};
use crate::frames::FrameStats;
use mcsapi_shell::{OutputTiming, Shell};

/// What one tick of the frame timer did.
pub(super) enum Tick {
    /// Drew a frame.
    Drawn,
    /// Copied the frame drawn before with the cursor somewhere else.
    Cursor,
    /// Drew nothing: the display was off or had frames enough queued.
    Busy,
    /// Drew nothing: nothing on screen changed.
    Idle,
}

/// Draws a frame when one is due, for as long as the session runs.
pub(super) fn start<S: Shell + 'static>(handle: &LoopHandle<'static, Host<S>>) -> Result {
    handle.insert_source(Timer::immediate(), |deadline, (), host| {
        let start = Instant::now();
        host.enhanced_assistance_rested(start);
        let tick = host.render();
        let interval = host.frame_interval();
        if FrameStats::enabled() {
            match tick {
                Tick::Drawn => host.frames.drawn(start, start.elapsed()),
                Tick::Cursor => host.frames.cursor(start, start.elapsed()),
                Tick::Busy => host.frames.skipped(),
                Tick::Idle => host.frames.idle(),
            }
            host.frames.report(Instant::now(), interval);
        }
        TimeoutAction::ToInstant(next_tick(deadline, interval, Instant::now()))
    })?;
    Ok(())
}

/// When the frame after the one due at `deadline` is due: a whole number
/// of `interval`s on, so frames keep the rate the shell asked for however
/// long each takes to draw. Counting from the end of drawing instead added
/// the drawing time to every frame: 16.7 ms frames that took 6 ms to draw
/// came at 44 fps, not 60. Ticks a slow frame overran are skipped rather
/// than drawn back to back, and after a long stall (a suspend, a VT switch)
/// the count starts again from now.
fn next_tick(deadline: Instant, interval: Duration, now: Instant) -> Instant {
    let next = deadline + interval;
    if next > now {
        return next;
    }
    let behind = now - deadline;
    if behind > Duration::from_secs(1) {
        return now + interval;
    }
    let missed: u32 = (behind.as_nanos() / interval.as_nanos().max(1)).nearest();
    deadline + interval * missed.saturating_add(1)
}

impl<S: Shell> Host<S> {
    pub(super) fn timing(&self) -> OutputTiming {
        OutputTiming {
            refresh_mhz: self.refresh_mhz,
            vrr: self.vrr,
        }
    }

    /// Follows the refresh rate of the monitor the session window is on
    /// (checked about once a second; the window can move between monitors)
    /// and advertises it to clients through the output mode.
    pub(super) fn update_refresh(&mut self) {
        if self
            .timing_checked
            .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.timing_checked = Some(Instant::now());
        // The bare seat's output says itself when its rate changes.
        #[cfg(feature = "kms")]
        if let Backend::Kms(_) = self.backend {
            return;
        }
        let refresh = self.backend.monitor_refresh();
        if refresh != self.refresh_mhz {
            self.refresh_mhz = refresh;
            if let Some(mode) = self.output.current_mode() {
                let mode = OutputMode {
                    refresh: refresh.nearest(),
                    ..mode
                };
                self.output
                    .change_current_state(Some(mode), None, None, None);
                self.output.set_preferred(mode);
            }
        }
    }

    /// The time until the next tick, as the shell asks for it.
    fn frame_interval(&self) -> Duration {
        self.shell
            .frame_interval(&self.timing())
            .clamp(Duration::from_millis(4), Duration::from_secs(1))
    }

    /// Whether this tick builds a frame (see `Redraw::dirty`), and if so
    /// whether it must draw the scene again whatever the frame holds: a
    /// client, the shell or the agent changed something the passes do not
    /// show.
    pub(super) fn frame_wanted(&mut self) -> Option<bool> {
        // Asked every tick, not only when nothing else wants a frame, so
        // the shell can keep track of what it last showed.
        let shell = self.shell.needs_frame();
        // A request due before the tick after this one is drawn now; that
        // tick would come later than it asked for.
        let by = Instant::now() + self.frame_interval() / 2;
        let asked = self.redraw.canvases.take_due(by);
        // The agent's queue moves one command per frame, and its reads wait
        // for the frames that show what came before them.
        let agent = !self.agent.queue.is_empty()
            || self.agent.settle > 0
            || !self.agent.captures.is_empty();
        let forced = self.redraw.dirty || shell || agent;
        (forced || asked || self.redraw.moved || self.redraw.requested).then_some(forced)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_keep_their_rate_however_long_they_take() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let frame = ms(16);
        // Drawn in 6 ms: the next is still 16 ms after this one was due.
        assert_eq!(next_tick(t0, frame, t0 + ms(6)), t0 + frame);
        // Due late by 3 ms and drawn in 6: the rate holds, not the delay.
        assert_eq!(next_tick(t0, frame, t0 + ms(9)), t0 + frame);
        // 40 ms to draw: the ticks it overran are skipped, not drawn at once.
        assert_eq!(next_tick(t0, frame, t0 + ms(40)), t0 + ms(48));
        // Exactly on a tick: that one is gone, so the one after.
        assert_eq!(next_tick(t0, frame, t0 + ms(32)), t0 + ms(48));
        // Back from a suspend: count from now.
        let back = t0 + Duration::from_secs(30);
        assert_eq!(next_tick(t0, frame, back), back + frame);
    }
}
