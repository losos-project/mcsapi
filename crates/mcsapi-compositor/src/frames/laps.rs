//! Where the time in one frame went.

use std::time::{Duration, Instant};

use mcsapi_gl::Current;
use tracing::debug;

use super::FrameStats;

/// Where the time in one frame went, pass by pass, for finding what to
/// make cheaper where the processor draws. Each lap waits for the GPU (or
/// llvmpipe) to finish what came before, which slows the frame and breaks
/// up its pipelining, so it is on only with `MCSAPI_PASS_TIMES=1` and the
/// frame log, and its numbers are for comparing passes with one another.
pub(crate) struct Laps {
    pub(super) last: Option<Instant>,
    laps: Vec<(&'static str, Duration)>,
}

impl Laps {
    pub(crate) fn start(gl: &Current<'_>) -> Self {
        let on = FrameStats::enabled()
            && std::env::var_os("MCSAPI_PASS_TIMES").is_some_and(|v| v == "1");
        if on {
            gl.finish();
        }
        Self {
            last: on.then(Instant::now),
            laps: Vec::new(),
        }
    }

    /// Whether passes are timed at all.
    pub(crate) fn on(&self) -> bool {
        self.last.is_some()
    }

    /// The pass named `name` ended here.
    pub(crate) fn lap(&mut self, gl: &Current<'_>, name: &'static str) {
        let Some(last) = self.last else { return };
        gl.finish();
        let now = Instant::now();
        self.laps.push((name, now - last));
        self.last = Some(now);
    }

    /// Logs the laps of a frame that drew `pixels` of the screen.
    pub(crate) fn log(self, pixels: i64) {
        if self.last.is_none() {
            return;
        }
        let passes: Vec<String> = self
            .laps
            .iter()
            .map(|(name, took)| format!("{name}={:.1}", took.as_secs_f64() * 1e3))
            .collect();
        debug!(target: "mcsapi_compositor::frames", pixels, "passes (ms) {}", passes.join(" "));
    }
}
