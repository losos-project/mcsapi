//! What clients say about themselves and their windows.

use mcsapi::WindowId;
use mcsapi_global_menu::Menu;

use crate::BusMenu;

/// The sandbox a window's client connected through: the metadata a sandbox
/// engine attached to the listening socket it opened with
/// `wp_security_context_v1` (Flatpak does this for every app it starts).
///
/// The client did not write any of it and cannot change it, so a shell can
/// show it as the truth about where a window came from: a window from a
/// virtual machine, say, framed in that machine's colour.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sandbox {
    /// Which sandbox, as a reverse-DNS name: `org.flatpak`, `org.libvirt`.
    pub engine: Option<String>,
    /// What the sandbox calls what runs in it: an app's ID, a machine's name.
    pub app_id: Option<String>,
    /// Which instance of it, as the sandbox counts them.
    pub instance_id: Option<String>,
}

/// A client's text field that has keyboard focus and asked for text input
/// (`zwp_text_input_v3`), as reported to [`Shell::text_input`](crate::Shell::text_input).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TextField {
    /// A password or PIN: nothing typed into it should be remembered.
    pub password: bool,
}

/// A request a client made about its own window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ClientRequest {
    /// Toggle maximized.
    Maximize,
    /// Minimize.
    Minimize,
    /// Have its whole display to itself (`true`), or go back.
    Fullscreen(bool),
}

/// Something a client says about one of its windows besides its title and
/// app ID, passed to [`Shell::window_hint`](crate::Shell::window_hint). Sent once when the window
/// is mapped for each hint already set, then on every change.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum WindowHint {
    /// The window belongs to another one (`xdg_toplevel.set_parent`, or a
    /// window of another client through `xdg-foreign`, as a portal's file
    /// chooser does), or to none any more. A shell usually keeps such a
    /// window above its parent, centred on it, instead of tiling it.
    Parent(Option<WindowId>),
    /// The window is a modal dialog (`xdg_dialog_v1`): its parent should not
    /// take input until it closes.
    Modal(bool),
    /// The window's own icon (`xdg_toplevel_icon_v1`), for a task list.
    Icon(Icon),
    /// A name for the window among its app's windows that stays the same
    /// between runs (`xdg_toplevel_tag_v1`): "main", "preferences". Suited
    /// for remembering where a window went; not translated.
    Tag(String),
    /// A translated, human-readable description of the window
    /// (`xdg_toplevel_tag_v1`), for a screen reader or a window list.
    Description(String),
    /// The size the window's content was committed at, in logical pixels:
    /// its xdg window geometry, else what its surfaces cover. Sent when it
    /// changes. A client may draw a floating window at a size other than
    /// the one it was configured to, as a fixed-size dialog or a window
    /// streamed from another system does; a shell fits such a window's
    /// frame to this so it has no empty space around it.
    Size((i32, i32)),
    /// The menus of the window's app (`mcsapi_global_menu_v1`), for the
    /// shell to show outside the window; none when it took them away. What
    /// the person picks goes back with
    /// [`Command::PickMenuItem`](crate::Command::PickMenuItem).
    Menus(Vec<Menu>),
    /// Where the window's menus are on the session bus, or that they are
    /// there no more. Only told where the compositor was asked to
    /// (`Compositor::bus_menus`).
    BusMenu(Option<BusMenu>),
}

/// A window's icon: a name from the icon theme, pixels, or both.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Icon {
    /// An icon theme name, such as `org.gnome.Nautilus`.
    pub name: Option<String>,
    /// The largest image the client provided.
    pub image: Option<IconImage>,
}

/// A square icon image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IconImage {
    /// Width and height in pixels.
    pub size: u32,
    /// Rows top to bottom, 4 bytes (RGBA, premultiplied alpha) per pixel,
    /// as [`canvas::Image::new`](mcsapi_canvas::Image::new) takes them.
    pub rgba: Vec<u8>,
}
