//! The accessibility tree of the desktop, and what is done to its elements.

use std::borrow::Cow;

use accesskit::{Action, NodeId, TreeUpdate};
use mcsapi_canvas::{Event as Happened, Id as Name};

use super::Host;
use mcsapi_a11y as a11y;
use mcsapi_shell::Shell;

/// What the tree is built from beside the windows, and who reads it.
pub(super) struct Access {
    /// The chrome's tree from its last frame.
    pub(super) chrome: Option<TreeUpdate>,
    pub(super) merger: a11y::Merger,
    #[cfg(feature = "atspi")]
    pub(super) atspi: Option<a11y::atspi::Bridge>,
}

impl<S: Shell> Host<S> {
    /// The merged accessibility tree of the chrome and the visible windows.
    pub(super) fn build_tree(&mut self) -> TreeUpdate {
        let placements = self.shell.placements();
        let labels: Vec<(String, String)> = placements
            .iter()
            .map(|p| self.window_label(p.window))
            .collect();
        let subtrees = self.shell.access_subtrees();
        let windows: Vec<a11y::WindowInfo<'_>> = placements
            .iter()
            .zip(&labels)
            .map(|(p, (title, app_id))| a11y::WindowInfo {
                window: p.window,
                title,
                app_id,
                frame: p.frame,
                focused: p.focused,
            })
            .collect();
        let canvas = self.access.chrome.as_ref().map(Cow::Borrowed);
        let canvas = canvas.map(|tree| (None, tree));
        let chrome: Vec<a11y::Chrome<'_>> = self.views().into_iter().chain(canvas).collect();
        self.access.merger.build(&chrome, &windows, &subtrees)
    }

    /// What is in the GPUI app's windows, topmost first. Nothing while
    /// locked, when none of it is seen.
    #[cfg(feature = "gpui")]
    fn views(&self) -> Vec<a11y::Chrome<'static>> {
        let layer = self.gpui.as_ref().filter(|_| !self.lock.locked);
        layer.map(super::gpui::Layer::views).unwrap_or_default()
    }

    #[cfg(not(feature = "gpui"))]
    fn views(&self) -> [a11y::Chrome<'static>; 0] {
        []
    }

    /// An action from an AT-SPI client (a screen reader, or an agent
    /// driving the desktop through AT-SPI).
    #[cfg(feature = "atspi")]
    pub(super) fn atspi_request(&mut self, request: accesskit::ActionRequest) {
        self.set_synthetic(true);
        let value = match &request.data {
            Some(accesskit::ActionData::Value(v)) => Some(v.to_string()),
            _ => None,
        };
        self.act(request.target_node, request.action, value);
    }

    /// Performs an accessibility action on a node of the merged tree.
    pub(super) fn act(&mut self, node: NodeId, action: Action, value: Option<String>) {
        // What the lock hides cannot be acted on either.
        if self.lock.locked {
            return;
        }
        match self.access.merger.source(node) {
            Some(a11y::Source::Window(window)) => {
                if matches!(action, Action::Focus | Action::Click) {
                    self.shell.focus(window);
                }
            }
            Some(a11y::Source::Shell(window, node, _)) => {
                let value = value.as_deref();
                self.shell.access_action(window, node, action, value);
            }
            // Everything named on the canvas is there to be clicked.
            Some(a11y::Source::Chrome(None, node)) if action == Action::Click => {
                let clicked = Happened::Clicked(Name::from_value(node.0));
                self.chrome_events.push(clicked);
            }
            #[cfg(feature = "gpui")]
            Some(a11y::Source::Chrome(Some(view), node)) => {
                self.act_in_view(view, node, action, value);
            }
            _ => {}
        }
    }

    /// Does it with the pointer and the keys, as injected input. So it is
    /// an agent's hand to the shell, and never confirms what only a person
    /// may, and it does nothing the person could not see happen.
    #[cfg(feature = "gpui")]
    fn act_in_view(&mut self, view: u64, node: NodeId, action: Action, value: Option<String>) {
        use mcsapi_shell::{Command, Input, Keysym, Modifiers, MouseButton};

        let point = self.gpui.as_ref().and_then(|layer| layer.point(view, node));
        let Some(at) = point.filter(|_| matches!(action, Action::Click | Action::SetValue)) else {
            return;
        };
        let click = Input::Click {
            x: at.x as i32,
            y: at.y as i32,
            button: MouseButton::Left,
        };
        let typed = value.filter(|_| action == Action::SetValue).map(|text| {
            let key = |sym, ctrl| Input::Key {
                sym,
                mods: Modifiers {
                    ctrl,
                    ..Modifiers::default()
                },
            };
            let text = if text.is_empty() {
                key(Keysym::BackSpace, false)
            } else {
                Input::Text(text)
            };
            [key(Keysym::a, true), text]
        });
        // Before anything asked for later.
        let inputs: Vec<_> = std::iter::once(click)
            .chain(typed.into_iter().flatten())
            .collect();
        for input in inputs.into_iter().rev() {
            self.agent.queue.push_front(Command::Input(input));
        }
    }
}
