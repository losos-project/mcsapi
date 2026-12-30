//! The process of a runtime client, which inherits its Wayland connection.
//!
//! The standard library cannot pass a descriptor on without unsafe code in
//! the child, and `posix_spawn` can.

use std::{
    collections::BTreeMap,
    ffi::{CString, OsStr, OsString},
    io,
    os::{
        fd::AsRawFd as _,
        unix::{ffi::OsStringExt as _, net::UnixStream},
    },
};

use nix::{
    spawn::{PosixSpawnAttr, PosixSpawnFileActions, PosixSpawnFlags, posix_spawnp},
    sys::signal::{SigSet, Signal as NixSignal},
};
use rustix::process::{Pid, Signal, WaitOptions, kill_process, waitpid};

/// The environment variables a process starts with.
pub(super) struct Environment(BTreeMap<OsString, OsString>);

impl Environment {
    /// Those of this process.
    pub(super) fn inherited() -> Self {
        Self(std::env::vars_os().collect())
    }

    pub(super) fn with(mut self, name: &str, value: impl AsRef<OsStr>) -> Self {
        self.0.insert(name.into(), value.as_ref().to_owned());
        self
    }

    pub(super) fn without(mut self, name: &str) -> Self {
        self.0.remove(OsStr::new(name));
        self
    }

    /// Each as `NAME=value`.
    fn entries(self) -> io::Result<Vec<CString>> {
        self.0
            .into_iter()
            .map(|(mut entry, value)| {
                entry.push("=");
                entry.push(value);
                Ok(CString::new(entry.into_vec())?)
            })
            .collect()
    }
}

/// A process this one started.
pub(super) struct RuntimeProcess {
    pid: Pid,
    /// Whether it exited well, once it did. Its pid may then be another's.
    succeeded: Option<bool>,
}

impl RuntimeProcess {
    /// Starts `program` with `connection` open in it, and its number in
    /// `WAYLAND_SOCKET`: libwayland connects to that before `WAYLAND_DISPLAY`,
    /// and closes it once connected.
    pub(super) fn start(
        program: &str,
        arguments: &[String],
        environment: Environment,
        connection: &UnixStream,
    ) -> io::Result<Self> {
        let program = CString::new(program)?;
        let mut argv = vec![program.clone()];
        for argument in arguments {
            argv.push(CString::new(argument.as_str())?);
        }
        let fd = connection.as_raw_fd();
        let environment = environment
            .with("WAYLAND_SOCKET", fd.to_string())
            .entries()?;
        // Duplicating a descriptor onto itself keeps it open in the child
        // alone: here it stays close-on-exec, so that no other program
        // started meanwhile gets the connection and its role.
        let mut files = PosixSpawnFileActions::init()?;
        files.add_dup2(fd, fd)?;
        let pid = posix_spawnp(&program, &files, &Self::signals()?, &argv, &environment)?;
        Ok(Self {
            pid: Pid::from_raw(pid.as_raw()).ok_or(io::ErrorKind::InvalidData)?,
            succeeded: None,
        })
    }

    /// Signals as the standard library leaves them to a child: none blocked,
    /// and SIGPIPE, which Rust programs ignore, ends it again.
    fn signals() -> io::Result<PosixSpawnAttr> {
        let mut signals = PosixSpawnAttr::init()?;
        signals.set_flags(
            PosixSpawnFlags::POSIX_SPAWN_SETSIGMASK | PosixSpawnFlags::POSIX_SPAWN_SETSIGDEF,
        )?;
        signals.set_sigmask(&SigSet::empty())?;
        signals.set_sigdefault(&SigSet::from(NixSignal::SIGPIPE))?;
        Ok(signals)
    }

    /// Whether it exited well, or None while it runs.
    pub(super) fn succeeded(&mut self) -> Option<bool> {
        self.wait(WaitOptions::NOHANG);
        self.succeeded
    }

    /// Kills it if it still runs, and waits until it is gone.
    pub(super) fn end(&mut self) {
        if self.succeeded().is_none() {
            let _ = kill_process(self.pid, Signal::KILL);
            self.wait(WaitOptions::empty());
        }
    }

    fn wait(&mut self, options: WaitOptions) {
        if self.succeeded.is_some() {
            return;
        }
        let waited = rustix::io::retry_on_intr(|| waitpid(Some(self.pid), options));
        if let Ok(Some((_, status))) = waited {
            self.succeeded = Some(status.exit_status() == Some(0));
        }
    }
}

#[cfg(test)]
mod tests;
