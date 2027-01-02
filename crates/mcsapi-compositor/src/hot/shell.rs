//! Every [`Shell`] method, called through the jump table.

use mcsapi::WindowId;

use mcsapi_a11y as a11y;
use mcsapi_canvas::{Canvas, Painter, Pos2, Rect};
use mcsapi_shell::{Capture, ClientRequest, Command, KeyInput, KeyRoute, Placement, Shell};

/// Writes each method as a call of the shell's own through [`hot!`].
macro_rules! forward {
    ($(fn $name:ident(&$($this:ident)+ $(, $arg:ident: $ty:ty)*) $(-> $ret:ty)?;)*) => {
        $(fn $name(&$($this)+ $(, $arg: $ty)*) $(-> $ret)? {
            hot!(S::$name, &$($this)+.0 $(, $arg)*)
        })*
    };
}

impl<S: Shell> Shell for super::Hot<S> {
    forward! {
        fn map_window(&mut self, app_id: &str, title: &str) -> WindowId;
        fn unmap_window(&mut self, window: WindowId);
        fn set_displays(&mut self, displays: &[mcsapi_shell::Display]);
        fn set_output(&mut self, size: (i32, i32));
        fn focused(&self) -> Option<WindowId>;
        fn placements(&self) -> Vec<Placement>;
        fn set_title(&mut self, window: WindowId, title: &str);
        fn set_app_id(&mut self, window: WindowId, app_id: &str);
        fn window_sandbox(&mut self, window: WindowId, sandbox: &mcsapi_shell::Sandbox);
        fn window_process(&mut self, window: WindowId, pid: u32);
        fn window_waits(&mut self, process: u32) -> Option<(i32, i32)>;
        fn waiting_drew(&mut self, process: u32);
        fn window_responding(&mut self, window: WindowId, responding: bool);
        fn focus(&mut self, window: WindowId);
        fn session_started(&mut self, wayland_display: &str);
        fn tick(&mut self);
        fn needs_frame(&mut self) -> bool;
        fn chrome_wants_pointer(&self, at: (i32, i32)) -> bool;
        fn hold_press(&mut self, from: (i32, i32), to: (i32, i32)) -> mcsapi_shell::Hold;
        fn pointer_down(&mut self, at: (i32, i32), time_ms: u64) -> mcsapi_shell::Press;
        fn pointer_motion(&mut self, at: (i32, i32));
        fn pointer_up(&mut self);
        fn key(&mut self, key: &KeyInput) -> KeyRoute;
        fn layout_switched(&mut self, name: &str);
        fn gesture(&mut self, event: &mcsapi_shell::GestureEvent) -> bool;
        fn client_request(&mut self, window: WindowId, request: ClientRequest);
        fn paint_background(&mut self, painter: &Painter, screen: Rect);
        fn paint_decoration(&mut self, painter: &Painter, placement: &Placement);
        fn paint_agent_label(&mut self, painter: &Painter, at: Pos2, label: &str);
        fn wants_window_pictures(&self) -> bool;
        fn window_pictures(&mut self, pictures: Option<mcsapi_shell::WindowPictures>);
        fn chrome(&mut self, canvas: &Canvas, elapsed_ms: u32);
        fn blur_regions(&self) -> Vec<mcsapi_shell::Blur>;
        fn frame_interval(&self, timing: &mcsapi_shell::OutputTiming) -> std::time::Duration;
        fn spawn_argv(&mut self, app: &str) -> Vec<String>;
        fn set_reserved(&mut self, reserved: mcsapi_shell::Reserved);
        fn take_commands(&mut self) -> Vec<Command>;
        fn access_subtrees(&mut self) -> Vec<a11y::Subtree>;
        fn access_action(
            &mut self,
            window: WindowId,
            node: accesskit::NodeId,
            action: accesskit::Action,
            value: Option<&str>
        );
        fn described(&mut self, request: u64, tree: a11y::Snapshot);
        fn captured(&mut self, request: u64, frame: Result<Capture, String>);
        fn input_source(&mut self, synthetic: bool);
        fn text_input(&mut self, field: Option<mcsapi_shell::TextField>);
        fn window_hint(&mut self, window: WindowId, hint: mcsapi_shell::WindowHint);
        fn bell(&mut self, window: Option<WindowId>);
        fn may_come_forward(&self, process: u32) -> bool;
        fn activate(&mut self, window: WindowId);
        fn idle_inhibited(&mut self, inhibited: bool);
        fn session_locked(&mut self, locked: bool);
        fn workspaces(&self) -> Vec<mcsapi_shell::WorkspaceInfo>;
        fn activate_workspace(&mut self, id: &str);
        fn inhibit_shortcuts(&mut self, window: WindowId) -> bool;
        fn keeps_key(&self, key: &KeyInput) -> bool;
    }
}
