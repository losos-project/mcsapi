//! Carrying out what the shell and the agent queued.

use smithay::input::keyboard::XkbConfig;
use tracing::warn;

use super::Host;
use mcsapi_a11y as a11y;
use mcsapi_protocols::input_method::InputMethod;
use mcsapi_shell::{
    Command, Shell,
    skydive::{CaptureRequest, HitRegions},
};

impl<S: Shell + 'static> Host<S> {
    /// Carries out commands the shell queued.
    pub(super) fn run_commands(&mut self) {
        loop {
            let commands = self.shell.take_commands();
            if commands.is_empty() {
                return;
            }
            self.dirty = true;
            for command in commands {
                match command {
                    Command::Launch(app) => self.launch(&app),
                    Command::ShowWaiting(process) => self.show_waiting(process),
                    Command::Close(window) => self.close(window),
                    Command::Runtime(client) => self.spawn_runtime(client),
                    Command::Quit => self.signal.stop(),
                    Command::Keymap {
                        layout,
                        variant,
                        options,
                    } => self.set_keymap(&layout, &variant, &options),
                    Command::Sandbox { socket, sandbox } => self.security.listen(socket, sandbox),
                    Command::CloseSandbox(socket) => self.security.close(&socket),
                    Command::StartSkydive => self.start_skydive(),
                    Command::StopSkydive(reason) => self.stop_skydive(reason),
                    Command::SetSkydiveHotkey(hotkey) => self.kill_switch.set_hotkey(hotkey),
                    Command::SetSkydiveHitRegions(geometries) => {
                        self.skydive_hit_regions = HitRegions::from_geometries(&geometries);
                    }
                    command @ Command::SetAgentCursor { .. } => self.set_agent_cursor(command),
                    command @ (Command::Describe(_)
                    | Command::Capture(_)
                    | Command::CaptureWith { .. }) => {
                        // The shell may just have changed; show it drawn.
                        self.settle = self.settle.max(2);
                        self.agent_queue.push_back(command);
                    }
                    command @ (Command::Act { .. } | Command::Input(_)) => {
                        self.agent_queue.push_back(command);
                    }
                    // Commands added later are ignored until handled.
                    #[allow(unreachable_patterns)]
                    _ => {}
                }
            }
        }
    }

    /// Compiles and installs a new keymap; clients get it with their next
    /// key event. A name xkbcommon does not know keeps the current keymap.
    fn set_keymap(&mut self, layout: &str, variant: &str, options: &str) {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        let config = XkbConfig {
            layout,
            variant,
            options: (!options.is_empty()).then(|| options.to_owned()),
            ..XkbConfig::default()
        };
        if let Err(e) = keyboard.set_xkb_config(self, config) {
            warn!(?layout, ?variant, error = ?e, "cannot set keymap");
            return;
        }
        InputMethod::send_keymap(self);
    }

    /// Carries out the next queued agent command, if it is its turn.
    pub(super) fn agent_step(&mut self) {
        self.settle = self.settle.saturating_sub(1);
        let reads = matches!(
            self.agent_queue.front(),
            Some(Command::Describe(_) | Command::Capture(_) | Command::CaptureWith { .. })
        );
        if reads && self.settle > 0 {
            return;
        }
        match self.agent_queue.pop_front() {
            Some(Command::Act { .. } | Command::Input(_)) if self.skydive_takeover.is_on() => {}
            Some(Command::Describe(request)) => {
                let tree = self.build_tree();
                let snapshot = a11y::snapshot(&self.merger, &tree);
                self.shell.described(request, snapshot);
            }
            Some(Command::Capture(id)) => self.captures.push(CaptureRequest::new(id, false)),
            Some(Command::CaptureWith {
                id,
                exclude_overlay,
            }) => self.captures.push(CaptureRequest::new(id, exclude_overlay)),
            Some(Command::Act {
                element,
                action,
                value,
            }) => {
                self.set_synthetic(true);
                self.act(accesskit::NodeId(element), action, value);
                self.settle = 2;
            }
            Some(Command::Input(input)) => {
                self.inject(input);
                self.settle = 2;
            }
            _ => {}
        }
        self.run_commands();
    }

    /// Tells the shell when input switches between injected and real.
    pub(super) fn set_synthetic(&mut self, synthetic: bool) {
        if self.synthetic != synthetic {
            self.synthetic = synthetic;
            self.shell.input_source(synthetic);
        }
    }

    pub(super) fn now_ms(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }
}
