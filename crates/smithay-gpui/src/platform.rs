//! GPUI's headless Linux platform, with windows drawn offscreen.
//!
//! The headless platform already provides everything except the windows: the
//! executors, text shaping, timers. It draws nothing, so this wraps it,
//! forwards all of that, and swaps in windows that do draw, and a clipboard.

mod pump;
mod windows;

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use futures::channel::mpsc::UnboundedReceiver;
use futures::channel::oneshot;
use gpui::{
    Action, ActivityGuard, AnyWindowHandle, BackgroundExecutor, ClipboardItem, CursorStyle,
    ForegroundExecutor, Keymap, Menu, MenuItem, PathPromptOptions, Platform, PlatformDisplay,
    PlatformKeyboardLayout, PlatformKeyboardMapper, PlatformTextSystem, PlatformWindow, Task,
    ThermalState, WindowAppearance, WindowKind, WindowParams,
};

use crate::display::OutputDisplay;
use crate::link::Link;
use crate::window::{OffscreenWindow, WindowState};
use crate::{Cursor, Event, Popup, Request, WindowId};
use pump::Pump;
use windows::Windows;

/// Forwards required methods of [`Platform`] to the platform wrapped.
macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {
        $(fn $name(&self $(, $arg: $ty)*) $(-> $ret)? { self.inner.$name($($arg),*) })*
    };
}

/// The platform GPUI runs on inside the compositor.
pub(crate) struct SmithayPlatform {
    inner: Rc<dyn Platform>,
    link: Link,
    display: Rc<OutputDisplay>,
    windows: Rc<Windows>,
    requests: RefCell<Option<UnboundedReceiver<Request>>>,
    /// What was copied last in the app; the headless platform keeps nothing.
    copied: RefCell<Option<ClipboardItem>>,
}

impl SmithayPlatform {
    pub(crate) fn new(
        width: f32,
        height: f32,
        link: Link,
        requests: UnboundedReceiver<Request>,
    ) -> Self {
        Self {
            inner: gpui_platform::current_platform(true),
            link,
            display: Rc::new(OutputDisplay::new(width, height)),
            windows: Rc::new(Windows::default()),
            requests: RefCell::new(Some(requests)),
            copied: RefCell::default(),
        }
    }
}

impl Platform for SmithayPlatform {
    forward! {
        background_executor() -> BackgroundExecutor;
        foreground_executor() -> ForegroundExecutor;
        text_system() -> Arc<dyn PlatformTextSystem>;
        quit();
        restart(binary_path: Option<PathBuf>, arguments: Vec<OsString>);
        activate(ignoring_other_apps: bool);
        hide();
        hide_other_apps();
        unhide_other_apps();
        window_appearance() -> WindowAppearance;
        open_url(url: &str);
        on_open_urls(callback: Box<dyn FnMut(Vec<String>)>);
        register_url_scheme(url: &str) -> Task<anyhow::Result<()>>;
        prompt_for_paths(options: PathPromptOptions)
            -> oneshot::Receiver<anyhow::Result<Option<Vec<PathBuf>>>>;
        prompt_for_new_path(directory: &Path, suggested_name: Option<&str>)
            -> oneshot::Receiver<anyhow::Result<Option<PathBuf>>>;
        can_select_mixed_files_and_dirs() -> bool;
        reveal_path(path: &Path);
        open_with_system(path: &Path);
        on_quit(callback: Box<dyn FnMut() -> bool>);
        on_reopen(callback: Box<dyn FnMut()>);
        on_system_sleep(callback: Box<dyn FnMut()>);
        on_system_wake(callback: Box<dyn FnMut()>);
        set_menus(menus: Vec<Menu>, keymap: &Keymap);
        set_dock_menu(menu: Vec<MenuItem>, keymap: &Keymap);
        on_app_menu_action(callback: Box<dyn FnMut(&dyn Action)>);
        on_will_open_app_menu(callback: Box<dyn FnMut()>);
        on_validate_app_menu_command(callback: Box<dyn FnMut(&dyn Action) -> bool>);
        thermal_state() -> ThermalState;
        on_thermal_state_change(callback: Box<dyn FnMut()>);
        prevent_idle_sleep(reason: &str) -> Task<anyhow::Result<ActivityGuard>>;
        app_path() -> anyhow::Result<PathBuf>;
        path_for_auxiliary_executable(name: &str) -> anyhow::Result<PathBuf>;
        hide_cursor_until_mouse_moves();
        is_cursor_visible() -> bool;
        should_auto_hide_scrollbars() -> bool;
        read_from_primary() -> Option<ClipboardItem>;
        write_to_primary(item: ClipboardItem);
        write_credentials(url: &str, username: &str, password: &[u8]) -> Task<anyhow::Result<()>>;
        read_credentials(url: &str) -> Task<anyhow::Result<Option<(String, Vec<u8>)>>>;
        delete_credentials(url: &str) -> Task<anyhow::Result<()>>;
        keyboard_layout() -> Box<dyn PlatformKeyboardLayout>;
        keyboard_mapper() -> Rc<dyn PlatformKeyboardMapper>;
        on_keyboard_layout_change(callback: Box<dyn FnMut()>);
    }

    fn run(&self, on_finish_launching: Box<dyn FnOnce()>) {
        if let Some(requests) = self.requests.borrow_mut().take() {
            let pump = Pump::new(self.inner.clone(), self.windows.clone(), requests);
            self.inner.foreground_executor().spawn(pump.run()).detach();
        }
        self.inner.run(on_finish_launching);
    }

    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        vec![self.display.clone()]
    }

    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        Some(self.display.clone())
    }

    fn active_window(&self) -> Option<AnyWindowHandle> {
        None
    }

    fn compositor_name(&self) -> &'static str {
        "smithay-gpui"
    }

    fn open_window(
        &self,
        handle: AnyWindowHandle,
        options: WindowParams,
    ) -> anyhow::Result<Box<dyn PlatformWindow>> {
        let title = options
            .titlebar
            .and_then(|bar| bar.title)
            .map(|title| title.to_string())
            .unwrap_or_default();
        let id = WindowId(handle.window_id().as_u64());
        let popup = match &options.kind {
            WindowKind::AnchoredPopup(popup) => Some(Popup::placed(popup, options.bounds.size)),
            _ => None,
        };
        let state = WindowState::open(
            id,
            self.link.clone(),
            self.display.clone(),
            options.bounds.size,
            title,
            popup,
        )?;
        self.windows.insert(id, &state);
        Ok(Box::new(OffscreenWindow(state)))
    }

    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        self.copied.borrow().clone()
    }

    fn write_to_clipboard(&self, item: ClipboardItem) {
        if let Some(text) = item.text() {
            self.link.emit(Event::Copied(text));
        }
        self.copied.replace(Some(item));
    }

    fn set_cursor_style(&self, style: CursorStyle) {
        self.link.emit(Event::Cursor(Cursor::from(style)));
    }
}
