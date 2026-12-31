//! `mcsapi_global_menu_v1`, generated from `protocols/`, which describes what
//! is generated here.

/// The protocol's objects as an app sees them.
#[cfg(feature = "client")]
pub mod client {
    use wayland_client;

    use self::interfaces::{
        MCSAPI_GLOBAL_MENU_MANAGER_V1_INTERFACE, MCSAPI_GLOBAL_MENU_V1_INTERFACE,
    };

    /// What the objects are called on the wire.
    pub mod interfaces {
        wayland_scanner::generate_interfaces!("protocols/mcsapi-global-menu-v1.xml");
    }

    wayland_scanner::generate_client_code!("protocols/mcsapi-global-menu-v1.xml");
}

/// The protocol's objects as a compositor sees them.
#[cfg(feature = "server")]
pub mod server {
    use wayland_server;

    use self::interfaces::{
        MCSAPI_GLOBAL_MENU_MANAGER_V1_INTERFACE, MCSAPI_GLOBAL_MENU_V1_INTERFACE,
    };

    /// What the objects are called on the wire.
    pub mod interfaces {
        wayland_scanner::generate_interfaces!("protocols/mcsapi-global-menu-v1.xml");
    }

    wayland_scanner::generate_server_code!("protocols/mcsapi-global-menu-v1.xml");
}

/// `gtk_shell1`, in which a GTK app says where on the session bus it has its
/// menus, as a compositor sees it.
#[cfg(feature = "server")]
pub mod gtk {
    use wayland_server;
    use wayland_server::protocol::wl_surface;

    use self::interfaces::{GTK_SHELL1_INTERFACE, GTK_SURFACE1_INTERFACE};

    /// What the objects are called on the wire.
    pub mod interfaces {
        use wayland_server::protocol::__interfaces::{WL_SURFACE_INTERFACE, wl_surface_interface};

        wayland_scanner::generate_interfaces!("protocols/gtk-shell.xml");
    }

    wayland_scanner::generate_server_code!("protocols/gtk-shell.xml");
}
