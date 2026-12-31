//! The desktop's place for menus, one for the whole app.

use futures::{StreamExt as _, channel::mpsc};
use gpui::{AnyWindowHandle, App, Global, Window};
use mcsapi_global_menu::{Connection, Error};
use tracing::debug;

use super::describe::Described;

/// The desktop's menus for this app, and what it shows there.
#[derive(Default)]
pub(super) struct Desktop {
    /// `None` where the desktop shows no menus of apps.
    connection: Option<Connection>,
    shown: Option<Shown>,
}

/// The menus the desktop shows, and the window they are of.
struct Shown {
    window: AnyWindowHandle,
    described: Described,
}

impl Global for Desktop {}

impl Desktop {
    /// Shows a window's menus in the desktop. Gives them back if the window
    /// has to show them itself.
    pub(super) fn show(described: Described, window: &Window, cx: &mut App) -> Option<Described> {
        if !cx.has_global::<Self>() {
            let desktop = Self::reach(cx);
            cx.set_global(desktop);
        }
        let desktop = cx.global_mut::<Self>();
        let Some(connection) = &desktop.connection else {
            return Some(described);
        };
        let ours = window.window_handle();
        if let Some(shown) = &desktop.shown {
            // The menus are those of the window with the keyboard, also
            // while the desktop has the keyboard for the menu itself.
            if shown.window != ours && !window.is_window_active() {
                return None;
            }
            if shown.described.menus == described.menus {
                desktop.shown = Some(Shown {
                    window: ours,
                    described,
                });
                return None;
            }
        }
        if let Err(error) = connection.show(&described.menus) {
            Self::unreachable(&error);
            *desktop = Self::default();
            return Some(described);
        }
        desktop.shown = Some(Shown {
            window: ours,
            described,
        });
        None
    }

    fn reach(cx: &App) -> Self {
        let (pick, mut picks) = mpsc::unbounded();
        let connection = Connection::open(move |id| {
            // Without a receiver the app is quitting.
            let _ = pick.unbounded_send(id);
        });
        match connection {
            Ok(connection) => {
                cx.spawn(async move |cx| {
                    while let Some(id) = picks.next().await {
                        cx.update(|cx| Self::picked(&id, cx));
                    }
                })
                .detach();
                Self {
                    connection: Some(connection),
                    shown: None,
                }
            }
            Err(error) => {
                Self::unreachable(&error);
                Self::default()
            }
        }
    }

    /// Does what the picked item says, in the window the menus are of.
    fn picked(id: &str, cx: &mut App) {
        let Some(shown) = &cx.global::<Self>().shown else {
            return;
        };
        let (window, action) = (shown.window, shown.described.action(id));
        if let Some(action) = action {
            // The window may have closed since.
            let _ = window.update(cx, |_, window, cx| window.dispatch_action(action, cx));
        }
    }

    fn unreachable(error: &Error) {
        debug!(%error, "the menus are in the app's own windows");
    }
}
