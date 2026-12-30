//! Starting apps and runtime clients, and what happens when they exit.

use std::{os::unix::net::UnixStream, process::Command as Process, sync::Arc, time::Instant};

use tracing::warn;

use super::{
    Host,
    client::ClientState,
    runtime_process::{Environment, RuntimeProcess},
};
use mcsapi_shell::{AfterExit, RuntimeClient, Shell};

/// A running [`RuntimeClient`].
pub(super) struct RuntimeChild {
    pub(super) client: RuntimeClient,
    process: RuntimeProcess,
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
            let succeeded = r.process.succeeded();
            if let Some(succeeded) = succeeded {
                self.shell.runtime_exited(&r.client.argv, succeeded);
                match r.client.after_exit(r.started, Instant::now()) {
                    AfterExit::Restart => restart.push(r.client.clone()),
                    AfterExit::EndSession => end = true,
                    AfterExit::Nothing => {}
                }
            }
            succeeded.is_none()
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
        for child in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
        for runtime in &mut self.panels.runtime {
            runtime.process.end();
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
        let environment = Environment::inherited()
            .with("WAYLAND_DISPLAY", &self.socket_name)
            .with("MCSAPI_ROLE", client.role.as_str())
            .with("XDG_SESSION_TYPE", "wayland")
            .without("DISPLAY");
        // It is a part of the desktop, and draws where that does.
        let environment = self
            .backend
            .rendering()
            .environment()
            .fold(environment, |all, (name, value)| all.with(name, value));
        match RuntimeProcess::start(program, args, environment, &theirs) {
            Ok(process) => self.panels.runtime.push(RuntimeChild {
                client,
                process,
                started: Instant::now(),
            }),
            Err(e) => warn!(%program, error = %e, "cannot start"),
        }
        // The child has its copy; ours closes here.
        drop(theirs);
    }
}
