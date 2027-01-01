//! Running work on the shell from another thread.

use std::fmt;

use smithay::reexports::calloop::channel;

/// Work to run on the shell from another thread.
pub type Job<S> = Box<dyn FnOnce(&mut S) + Send>;

/// A [`Job`] on its way to the compositor.
pub(crate) struct Sent<S> {
    job: Job<S>,
    draws: bool,
}

impl<S> Sent<S> {
    /// Runs it on `shell`. Whether the screen may have changed.
    pub(crate) fn run(self, shell: &mut S) -> bool {
        (self.job)(shell);
        self.draws
    }
}

/// Sends [`Job`]s to a running compositor, for example from an IPC thread.
pub struct Remote<S>(pub(crate) channel::Sender<Sent<S>>);

impl<S> Clone for Remote<S> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<S> fmt::Debug for Remote<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Remote")
    }
}

impl<S> Remote<S> {
    /// Queues `job`, after which the screen is drawn again; returns `false`
    /// once the compositor has stopped.
    pub fn run(&self, job: impl FnOnce(&mut S) + Send + 'static) -> bool {
        self.send(Box::new(job), true)
    }

    /// Queues `job`, which only looks at the shell: it alone has nothing
    /// drawn, so a program may ask as often as it likes. Returns `false` once
    /// the compositor has stopped.
    pub fn look(&self, job: impl FnOnce(&mut S) + Send + 'static) -> bool {
        self.send(Box::new(job), false)
    }

    fn send(&self, job: Job<S>, draws: bool) -> bool {
        self.0.send(Sent { job, draws }).is_ok()
    }
}

#[cfg(test)]
mod tests;
