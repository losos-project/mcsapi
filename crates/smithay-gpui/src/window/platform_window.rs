//! GPUI's view of a window.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Bounds, Capslock, DispatchEventResult, GpuSpecs, Modifiers, Pixels, PlatformAtlas,
    PlatformDisplay, PlatformInput, PlatformInputHandler, PlatformWindow, Point, PromptButton,
    PromptLevel, RequestFrameOptions, Scene, Size, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowControlArea, WindowVisibility,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

use super::WindowState;
use crate::Event;

/// Methods that store the callback GPUI hands them.
macro_rules! hooks {
    ($($name:ident => $slot:ident: $ty:ty;)*) => {
        $(fn $name(&self, callback: Box<$ty>) { self.0.callbacks.$slot.set(callback); })*
    };
}

/// The handle GPUI keeps for a window; dropping it closes the window.
pub(crate) struct OffscreenWindow(pub(crate) Rc<WindowState>);

impl Drop for OffscreenWindow {
    fn drop(&mut self) {
        self.0.link.emit(Event::Closed(self.0.id));
    }
}

impl HasWindowHandle for OffscreenWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Err(HandleError::NotSupported)
    }
}

impl HasDisplayHandle for OffscreenWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Err(HandleError::NotSupported)
    }
}

impl PlatformWindow for OffscreenWindow {
    fn bounds(&self) -> Bounds<Pixels> {
        Bounds::new(Point::default(), self.0.geometry.get().size)
    }

    fn is_maximized(&self) -> bool {
        false
    }

    fn window_bounds(&self) -> WindowBounds {
        WindowBounds::Windowed(self.bounds())
    }

    fn content_size(&self) -> Size<Pixels> {
        self.0.geometry.get().size
    }

    fn resize(&mut self, new: Size<Pixels>) {
        let scale = self.0.geometry.get().scale;
        self.0.resize(new.width.into(), new.height.into(), scale);
    }

    fn scale_factor(&self) -> f32 {
        self.0.geometry.get().scale
    }

    fn appearance(&self) -> WindowAppearance {
        WindowAppearance::Dark
    }

    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        Some(self.0.display.clone())
    }

    fn mouse_position(&self) -> Point<Pixels> {
        self.0.pointer.borrow().position()
    }

    fn modifiers(&self) -> Modifiers {
        self.0.modifiers.get()
    }

    fn capslock(&self) -> Capslock {
        Capslock::default()
    }

    fn set_input_handler(&mut self, input_handler: PlatformInputHandler) {
        *self.0.handler.borrow_mut() = Some(input_handler);
    }

    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        self.0.handler.borrow_mut().take()
    }

    fn prompt(
        &self,
        _level: PromptLevel,
        _msg: &str,
        _detail: Option<&str>,
        _answers: &[PromptButton],
    ) -> Option<futures::channel::oneshot::Receiver<usize>> {
        None
    }

    fn activate(&self) {
        self.0.set_active(true);
    }

    fn is_active(&self) -> bool {
        self.0.active.get()
    }

    fn visibility(&self) -> WindowVisibility {
        WindowVisibility::Visible
    }

    fn is_hovered(&self) -> bool {
        self.0.hovered.get()
    }

    fn background_appearance(&self) -> WindowBackgroundAppearance {
        self.0.background.get()
    }

    fn set_title(&mut self, title: &str) {
        self.0.rename(title);
    }

    fn get_title(&self) -> String {
        self.0.title.borrow().clone()
    }

    fn set_background_appearance(&self, background: WindowBackgroundAppearance) {
        self.0.background.set(background);
    }

    fn minimize(&self) {}

    fn zoom(&self) {}

    fn toggle_fullscreen(&self) {
        self.0.fullscreen.set(!self.0.fullscreen.get());
    }

    fn is_fullscreen(&self) -> bool {
        self.0.fullscreen.get()
    }

    hooks! {
        on_input => input: dyn FnMut(PlatformInput) -> DispatchEventResult;
        on_active_status_change => active: dyn FnMut(bool);
        on_hover_status_change => hover: dyn FnMut(bool);
        on_resize => resize: dyn FnMut(Size<Pixels>, f32);
        on_should_close => should_close: dyn FnMut() -> bool;
        on_hit_test_window_control => hit_test: dyn FnMut() -> Option<WindowControlArea>;
        on_close => close: dyn FnOnce();
    }

    fn on_request_frame(&self, callback: Box<dyn FnMut(RequestFrameOptions)>) {
        self.0.callbacks.request_frame.set(callback);
        self.0.first_frame();
    }

    fn on_visibility_change(&self, _callback: Box<dyn FnMut(WindowVisibility)>) {}

    fn on_moved(&self, _callback: Box<dyn FnMut()>) {}

    fn on_appearance_changed(&self, _callback: Box<dyn FnMut()>) {}

    fn draw(&self, scene: &Scene) {
        self.0.paint(scene);
    }

    fn schedule_frame(&self) {
        self.0.want_frame(false);
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.atlas.clone()
    }

    fn is_subpixel_rendering_supported(&self) -> bool {
        false
    }

    fn update_ime_position(&self, _bounds: Bounds<Pixels>) {}

    fn gpu_specs(&self) -> Option<GpuSpecs> {
        None
    }
}
