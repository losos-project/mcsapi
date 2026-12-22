//! What the API tests share.

use mcsapi::WindowId;
use mcsapi_compositor::{Placement, Shell};

/// A shell with no windows.
pub struct Empty;

impl Shell for Empty {
    fn map_window(&mut self, _app_id: &str, _title: &str) -> WindowId {
        WindowId::new(1).unwrap()
    }
    fn unmap_window(&mut self, _window: WindowId) {}
    fn set_output(&mut self, _size: (i32, i32)) {}
    fn focused(&self) -> Option<WindowId> {
        None
    }
    fn placements(&self) -> Vec<Placement> {
        Vec::new()
    }
}
