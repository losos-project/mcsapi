//! Jobs sent to a running compositor from other threads.

use std::fmt;

use smithay::reexports::calloop::channel;

/// Work to run on the shell from another thread.
pub type Job<S> = Box<dyn FnOnce(&mut S) + Send>;

/// Sends [`Job`]s to a running compositor, for example from an IPC thread.
pub struct Remote<S>(pub(crate) channel::Sender<Job<S>>);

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
    /// Queues `job`; returns `false` once the compositor has stopped.
    pub fn run(&self, job: impl FnOnce(&mut S) + Send + 'static) -> bool {
        self.0.send(Box::new(job)).is_ok()
    }
}
