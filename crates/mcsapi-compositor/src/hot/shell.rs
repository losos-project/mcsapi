//! Every [`Shell`] method, called through the jump table.

use mcsapi::WindowId;

use crate::{
    Capture, ClientRequest, Command, KeyInput, KeyRoute, Placement, Shell, a11y, accesskit,
    canvas::{Canvas, Painter, Pos2, Rect},
};

impl<S: Shell> Shell for super::Hot<S> {
    fn map_window(&mut self, app_id: &str, title: &str) -> WindowId {
        hot!(S::map_window, &mut self.0, app_id, title)
    }

    fn unmap_window(&mut self, window: WindowId) {
        hot!(S::unmap_window, &mut self.0, window)
    }

    fn set_output(&mut self, size: (i32, i32)) {
        hot!(S::set_output, &mut self.0, size)
    }

    fn focused(&self) -> Option<WindowId> {
        hot!(S::focused, &self.0)
    }

    fn placements(&self) -> Vec<Placement> {
        hot!(S::placements, &self.0)
    }

    fn set_title(&mut self, window: WindowId, title: &str) {
        hot!(S::set_title, &mut self.0, window, title)
    }

    fn set_app_id(&mut self, window: WindowId, app_id: &str) {
        hot!(S::set_app_id, &mut self.0, window, app_id)
    }

    fn window_sandbox(&mut self, window: WindowId, sandbox: &crate::Sandbox) {
        hot!(S::window_sandbox, &mut self.0, window, sandbox)
    }

    fn window_process(&mut self, window: WindowId, pid: u32) {
        hot!(S::window_process, &mut self.0, window, pid)
    }

    fn window_responding(&mut self, window: WindowId, responding: bool) {
        hot!(S::window_responding, &mut self.0, window, responding)
    }

    fn focus(&mut self, window: WindowId) {
        hot!(S::focus, &mut self.0, window)
    }

    fn session_started(&mut self, wayland_display: &str) {
        hot!(S::session_started, &mut self.0, wayland_display)
    }

    fn tick(&mut self) {
        hot!(S::tick, &mut self.0)
    }

    fn needs_frame(&mut self) -> bool {
        hot!(S::needs_frame, &mut self.0)
    }

    fn chrome_wants_pointer(&self, at: (i32, i32)) -> bool {
        hot!(S::chrome_wants_pointer, &self.0, at)
    }

    fn pointer_down(&mut self, at: (i32, i32), time_ms: u64) -> crate::Press {
        hot!(S::pointer_down, &mut self.0, at, time_ms)
    }

    fn pointer_motion(&mut self, at: (i32, i32)) {
        hot!(S::pointer_motion, &mut self.0, at)
    }

    fn pointer_up(&mut self) {
        hot!(S::pointer_up, &mut self.0)
    }

    fn key(&mut self, key: &KeyInput) -> KeyRoute {
        hot!(S::key, &mut self.0, key)
    }

    fn gesture(&mut self, event: &crate::GestureEvent) -> bool {
        hot!(S::gesture, &mut self.0, event)
    }

    fn client_request(&mut self, window: WindowId, request: ClientRequest) {
        hot!(S::client_request, &mut self.0, window, request)
    }

    fn paint_background(&mut self, painter: &Painter, screen: Rect) {
        hot!(S::paint_background, &mut self.0, painter, screen)
    }

    fn paint_decoration(&mut self, painter: &Painter, placement: &Placement) {
        hot!(S::paint_decoration, &mut self.0, painter, placement)
    }

    fn paint_agent_label(&mut self, painter: &Painter, at: Pos2, label: &str) {
        hot!(S::paint_agent_label, &mut self.0, painter, at, label);
    }

    fn wants_window_pictures(&self) -> bool {
        hot!(S::wants_window_pictures, &self.0)
    }

    fn window_pictures(&mut self, pictures: Option<crate::WindowPictures>) {
        hot!(S::window_pictures, &mut self.0, pictures)
    }

    fn chrome(&mut self, canvas: &Canvas, elapsed_ms: u32) {
        hot!(S::chrome, &mut self.0, canvas, elapsed_ms)
    }

    fn blur_regions(&self) -> Vec<crate::Blur> {
        hot!(S::blur_regions, &self.0)
    }

    fn frame_interval(&self, timing: &crate::OutputTiming) -> std::time::Duration {
        hot!(S::frame_interval, &self.0, timing)
    }

    fn spawn_argv(&mut self, app: &str) -> Vec<String> {
        hot!(S::spawn_argv, &mut self.0, app)
    }

    fn set_reserved(&mut self, reserved: crate::Reserved) {
        hot!(S::set_reserved, &mut self.0, reserved)
    }

    fn take_commands(&mut self) -> Vec<Command> {
        hot!(S::take_commands, &mut self.0)
    }

    fn access_subtrees(&mut self) -> Vec<a11y::Subtree> {
        hot!(S::access_subtrees, &mut self.0)
    }

    fn access_action(
        &mut self,
        window: WindowId,
        node: accesskit::NodeId,
        action: accesskit::Action,
        value: Option<&str>,
    ) {
        hot!(S::access_action, &mut self.0, window, node, action, value)
    }

    fn described(&mut self, request: u64, tree: a11y::Snapshot) {
        hot!(S::described, &mut self.0, request, tree)
    }

    fn captured(&mut self, request: u64, frame: Result<Capture, String>) {
        hot!(S::captured, &mut self.0, request, frame)
    }

    fn input_source(&mut self, synthetic: bool) {
        hot!(S::input_source, &mut self.0, synthetic)
    }

    fn text_input(&mut self, field: Option<crate::TextField>) {
        hot!(S::text_input, &mut self.0, field)
    }

    fn window_hint(&mut self, window: WindowId, hint: crate::WindowHint) {
        hot!(S::window_hint, &mut self.0, window, hint)
    }

    fn bell(&mut self, window: Option<WindowId>) {
        hot!(S::bell, &mut self.0, window)
    }

    fn activate(&mut self, window: WindowId) {
        hot!(S::activate, &mut self.0, window)
    }

    fn idle_inhibited(&mut self, inhibited: bool) {
        hot!(S::idle_inhibited, &mut self.0, inhibited)
    }

    fn session_locked(&mut self, locked: bool) {
        hot!(S::session_locked, &mut self.0, locked)
    }

    fn workspaces(&self) -> Vec<crate::WorkspaceInfo> {
        hot!(S::workspaces, &self.0)
    }

    fn activate_workspace(&mut self, id: &str) {
        hot!(S::activate_workspace, &mut self.0, id)
    }

    fn inhibit_shortcuts(&mut self, window: WindowId) -> bool {
        hot!(S::inhibit_shortcuts, &mut self.0, window)
    }
}
