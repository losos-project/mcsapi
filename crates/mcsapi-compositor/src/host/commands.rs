//! Carrying out what the shell and the agent queued.

use std::collections::VecDeque;

use mcsapi_nearest::Nearest as _;
use smithay::input::keyboard::XkbConfig;
use tracing::warn;

use super::{Host, keymap::Keymap};
use mcsapi_a11y as a11y;
use mcsapi_protocols::input_method::InputMethod;
use mcsapi_shell::{
    Command, Shell,
    enhanced_assistance::{CaptureRequest, HitRegions},
};

/// What the agent asked for that takes a frame or more.
#[derive(Default)]
pub(super) struct AgentWork {
    /// Captures waiting for the next frame.
    pub(super) captures: Vec<CaptureRequest>,
    /// Commands, carried out one per frame: a tree or capture taken right
    /// after input should show its result.
    pub(super) queue: VecDeque<Command>,
    /// Frames to wait after injected input before reading the tree or the
    /// screen: one for the app to handle it, one to draw the result.
    pub(super) settle: u8,
}

impl<S: Shell + 'static> Host<S> {
    /// Carries out commands the shell queued.
    pub(super) fn run_commands(&mut self) {
        loop {
            let commands = self.shell.take_commands();
            if commands.is_empty() {
                return;
            }
            self.redraw.dirty = true;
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
                    Command::Displays(layout) => self.arrange_displays(layout),
                    Command::Sandbox { socket, sandbox } => self.security.listen(socket, sandbox),
                    Command::CloseSandbox(socket) => self.security.close(&socket),
                    Command::PickMenuItem { window, item } => self.pick_menu_item(window, &item),
                    Command::StartEnhancedAssistance => self.start_enhanced_assistance(),
                    Command::StopEnhancedAssistance(reason) => {
                        self.stop_enhanced_assistance(reason);
                    }
                    Command::SetEnhancedAssistanceHotkey(hotkey) => {
                        self.enhanced_assistance.kill_switch.set_hotkey(hotkey);
                    }
                    Command::SetEnhancedAssistanceHitRegions(geometries) => {
                        self.enhanced_assistance.hit_regions =
                            HitRegions::from_geometries(&geometries);
                    }
                    command @ Command::SetAgentCursor { .. } => self.set_agent_cursor(command),
                    command @ (Command::Describe(_)
                    | Command::Capture(_)
                    | Command::CaptureWith { .. }) => {
                        // The shell may just have changed; show it drawn.
                        self.agent.settle = self.agent.settle.max(2);
                        self.agent.queue.push_back(command);
                    }
                    command @ (Command::Act { .. } | Command::Input(_)) => {
                        self.agent.queue.push_back(command);
                    }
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
            // A layout comes with its options, none included: the ones the
            // session began with may be about another layout.
            options: (!layout.is_empty() || !options.is_empty()).then(|| options.to_owned()),
            ..XkbConfig::default()
        };
        let keymap = Keymap::compile(&config);
        if let Err(e) = keyboard.set_xkb_config(self, config) {
            warn!(?layout, ?variant, error = ?e, "cannot set keymap");
            return;
        }
        if let Some(keymap) = keymap {
            self.keymap = keymap;
        }
        InputMethod::send_keymap(self);
    }

    /// Carries out the next queued agent command, if it is its turn.
    pub(super) fn agent_step(&mut self) {
        self.agent.settle = self.agent.settle.saturating_sub(1);
        let reads = matches!(
            self.agent.queue.front(),
            Some(Command::Describe(_) | Command::Capture(_) | Command::CaptureWith { .. })
        );
        if reads && self.agent.settle > 0 {
            return;
        }
        match self.agent.queue.pop_front() {
            Some(Command::Act { .. } | Command::Input(_))
                if self.enhanced_assistance.takeover.is_on() => {}
            Some(Command::Describe(request)) => {
                let tree = self.build_tree();
                let snapshot = a11y::snapshot(&self.access.merger, &tree);
                self.shell.described(request, snapshot);
            }
            Some(Command::Capture(id)) => self.agent.captures.push(CaptureRequest::new(id, false)),
            Some(Command::CaptureWith {
                id,
                exclude_overlay,
            }) => self
                .agent
                .captures
                .push(CaptureRequest::new(id, exclude_overlay)),
            Some(Command::Act {
                element,
                action,
                value,
            }) => {
                self.set_synthetic(true);
                self.act(accesskit::NodeId(element), action, value.as_deref());
                self.agent.settle = 2;
            }
            Some(Command::Input(input)) => {
                self.inject(input);
                self.agent.settle = 2;
            }
            _ => {}
        }
        self.run_commands();
    }

    /// Tells the shell when input switches between injected and real.
    pub(super) fn set_synthetic(&mut self, synthetic: bool) {
        if self.routing.synthetic != synthetic {
            self.routing.synthetic = synthetic;
            self.shell.input_source(synthetic);
        }
    }

    /// Milliseconds since the session began, as events carry them: after
    /// some 49 days they start again from 0.
    pub(super) fn now_ms(&self) -> u32 {
        (self.start.elapsed().as_millis() & u128::from(u32::MAX)).nearest()
    }
}
