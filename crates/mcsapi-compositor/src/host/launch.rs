//! Starting apps and runtime clients, and what happens when they exit.

use std::{
    io,
    os::{
        fd::AsRawFd,
        unix::{net::UnixStream, process::CommandExt},
    },
    process::{Child, Command as Process},
    sync::Arc,
    time::Instant,
};

use tracing::warn;

use super::{Host, client::ClientState};
use mcsapi_shell::{AfterExit, RuntimeClient, Shell};

/// A running [`RuntimeClient`].
pub(super) struct RuntimeChild {
    pub(super) client: RuntimeClient,
    pub(super) child: Child,
    started: Instant,
}

impl<S: Shell + 'static> Host<S> {
    pub(super) fn launch(&mut self, name: &str) {
        self.redraw.dirty = true;
        let argv = self.shell.spawn_argv(name);
        let Some((program, arguments)) = argv.split_first() else {
            return;
        };
        let lang = std::env::var("LANG")
            .ok()
            .filter(|l| l.to_uppercase().contains("UTF-8"))
            .unwrap_or_else(|| "C.UTF-8".into());
        // The launch is the user's action, so the window it opens may take
        // focus (`xdg_activation_v1`); DESKTOP_STARTUP_ID is the older name
        // GTK 3 also reads.
        let token = self.toplevels.launch_token();
        let spawned = Process::new(program)
            .args(arguments)
            .env("XDG_ACTIVATION_TOKEN", &token)
            .env("DESKTOP_STARTUP_ID", &token)
            .env("WAYLAND_DISPLAY", &self.socket_name)
            .env("XDG_SESSION_TYPE", "wayland")
            .env("GDK_BACKEND", "wayland")
            .env("QT_QPA_PLATFORM", "wayland")
            .env("LANG", lang)
            .env_remove("DISPLAY")
            .spawn();
        match spawned {
            Ok(child) => self.children.push(child),
            Err(e) => warn!(%name, error = %e, "cannot launch"),
        }
    }

    pub(super) fn reap_children(&mut self) {
        self.children
            .retain_mut(|child| child.try_wait().map_or(true, |status| status.is_none()));
        let mut restart = Vec::new();
        let mut end = false;
        self.panels.runtime.retain_mut(|r| {
            let status = r.child.try_wait().ok().flatten();
            if let Some(status) = status {
                self.shell.runtime_exited(&r.client.argv, status.success());
                match r.client.after_exit(r.started, Instant::now()) {
                    AfterExit::Restart => restart.push(r.client.clone()),
                    AfterExit::EndSession => end = true,
                    AfterExit::Nothing => {}
                }
            }
            status.is_none()
        });
        if end {
            self.signal.stop();
        }
        for client in restart {
            self.spawn_runtime(client);
        }
    }

    /// Ends every app and runtime client that the session started.
    pub(super) fn end_children(&mut self) {
        let runtime = self.panels.runtime.iter_mut().map(|r| &mut r.child);
        for child in self.children.iter_mut().chain(runtime) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Starts `client` on a private connection that carries its role.
    pub(super) fn spawn_runtime(&mut self, client: RuntimeClient) {
        let Some((program, args)) = client.argv.split_first() else {
            return;
        };
        let (ours, theirs) = match UnixStream::pair() {
            Ok(pair) => pair,
            Err(e) => {
                warn!(%program, error = %e, "cannot start");
                return;
            }
        };
        let state = ClientState {
            role: Some(client.role),
            ..ClientState::default()
        };
        if let Err(e) = self.display.insert_client(ours, Arc::new(state)) {
            warn!(%program, error = %e, "cannot start");
            return;
        }
        let fd = theirs.as_raw_fd();
        let mut process = Process::new(program);
        process
            .args(args)
            // libwayland connects to WAYLAND_SOCKET before WAYLAND_DISPLAY,
            // and closes the fd once connected.
            .env("WAYLAND_SOCKET", fd.to_string())
            .env("WAYLAND_DISPLAY", &self.socket_name)
            .env("MCSAPI_ROLE", client.role.as_str())
            .env("XDG_SESSION_TYPE", "wayland")
            // It is a part of the desktop, and draws where that does.
            .envs(self.backend.rendering().environment())
            .env_remove("DISPLAY");
        // SAFETY: fcntl is async-signal-safe and touches only the child's
        // copy of `fd`, which stays open in the parent until spawn returns.
        unsafe {
            process.pre_exec(move || {
                let flags = libc::fcntl(fd, libc::F_GETFD);
                if flags < 0 || libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        match process.spawn() {
            Ok(child) => self.panels.runtime.push(RuntimeChild {
                client,
                child,
                started: Instant::now(),
            }),
            Err(e) => warn!(%program, error = %e, "cannot start"),
        }
        // The child has its copy; ours closes here.
        drop(theirs);
    }
}
