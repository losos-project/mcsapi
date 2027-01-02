//! How long the graphics card takes, by its own clock.

use std::{collections::VecDeque, time::Duration};

use glow::HasContext as _;

use crate::{Current, Error, context::Owner};

/// Times what is drawn between [`Timer::start`] and [`Timer::stop`]. The
/// card says so some frames later, and nothing waits for it.
#[derive(Debug)]
pub struct Timer {
    owner: Owner,
    running: Option<glow::Query>,
    /// Asked for and not answered yet, the oldest first.
    waiting: VecDeque<glow::Query>,
}

impl Timer {
    /// A timer for the context of `gl`, where its driver has such a clock.
    /// # Errors
    /// When the driver has none.
    pub fn new(gl: &Current<'_>) -> Result<Self, Error> {
        let functions = gl.gl()?;
        let known = functions.supported_extensions();
        let clock = ["GL_EXT_disjoint_timer_query", "GL_ARB_timer_query"];
        let clock = clock.iter().any(|name| known.contains(*name));
        // OpenGL ES 2 has the questions only under other names.
        if !clock || functions.version().major < 3 {
            return Err(Error::Refused("the driver tells no times".into()));
        }
        Ok(Self {
            owner: gl.owner(),
            running: None,
            waiting: VecDeque::new(),
        })
    }

    /// Times what is drawn from now on, unless answers are long overdue.
    pub fn start(&mut self, gl: &Current<'_>) {
        self.stop(gl);
        let overdue = self.waiting.len() >= 8;
        let Some(gl) = gl.gl_for(self.owner).ok().filter(|_| !overdue) else {
            return;
        };
        // SAFETY: the context is current, and no other query of this kind
        // runs in it, as `stop` ended this timer's.
        self.running = unsafe { gl.create_query() }.ok().inspect(|query| unsafe {
            gl.begin_query(glow::TIME_ELAPSED, *query);
        });
    }

    /// Ends what [`Timer::start`] began, if anything.
    pub fn stop(&mut self, gl: &Current<'_>) {
        let Ok(gl) = gl.gl_for(self.owner) else {
            return;
        };
        if let Some(query) = self.running.take() {
            // SAFETY: the context is current, and the query runs in it.
            unsafe { gl.end_query(glow::TIME_ELAPSED) };
            self.waiting.push_back(query);
        }
    }

    /// The times that are known now and were not told yet, added up.
    pub fn told(&mut self, gl: &Current<'_>) -> Duration {
        let Ok(gl) = gl.gl_for(self.owner) else {
            return Duration::ZERO;
        };
        let mut all = Duration::ZERO;
        while let Some(&query) = self.waiting.front() {
            // SAFETY: the context is current, and the query is its own and
            // has ended. The time is asked for only once it is there.
            unsafe {
                if gl.get_query_parameter_u32(query, glow::QUERY_RESULT_AVAILABLE) == 0 {
                    break;
                }
                let took = gl.get_query_parameter_u32(query, glow::QUERY_RESULT);
                // More than it can say: Mesa's llvmpipe does so for the first
                // one, which began before it had a clock.
                if took != u32::MAX {
                    all += Duration::from_nanos(took.into());
                }
                gl.delete_query(query);
            }
            self.waiting.pop_front();
        }
        all
    }
}
