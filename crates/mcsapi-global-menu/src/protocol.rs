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
