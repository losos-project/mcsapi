//! Menus an app has on the session bus rather than on its connection here.

/// Where on the session bus a window's menus are. An app says so itself, and
/// can name what is another's: before showing menus from there, a shell
/// checks that `service` belongs to the window's process.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BusMenu {
    /// A `com.canonical.dbusmenu`, which Qt, KDE and Firefox have.
    Dbusmenu {
        /// The app's name on the bus.
        service: String,
        /// The menu's object.
        path: String,
    },
    /// An `org.gtk.Menus`, which GTK and `LibreOffice` have.
    Gtk(GtkMenu),
}

/// A GTK app's menu bar, and the actions behind its items.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GtkMenu {
    /// The app's name on the bus.
    pub service: String,
    /// The object that has the menu bar.
    pub menu_bar: String,
    /// The one with the window's own actions (`win.`).
    pub window: Option<String>,
    /// The one with the actions of the whole app (`app.`).
    pub application: Option<String>,
}
