//! `gtk_shell1` as an app sees it.

use wayland_client::{self, protocol::wl_surface};

use self::interfaces::{GTK_SHELL1_INTERFACE, GTK_SURFACE1_INTERFACE};

mod interfaces {
    use wayland_client::protocol::__interfaces::{WL_SURFACE_INTERFACE, wl_surface_interface};

    wayland_scanner::generate_interfaces!("../mcsapi-global-menu/protocols/gtk-shell.xml");
}

wayland_scanner::generate_client_code!("../mcsapi-global-menu/protocols/gtk-shell.xml");
