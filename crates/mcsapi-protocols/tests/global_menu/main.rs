//! An app shows its menus in the desktop and is told what is picked, over a
//! real connection between the two.

mod desktop;

use desktop::Desktop;
use mcsapi_global_menu::{Entry, Item, Mark, Menu};

fn item(id: &str, disabled: bool) -> Entry {
    Entry::Item(Item {
        id: id.to_owned(),
        label: id.to_uppercase(),
        shortcut: Some("Ctrl+N".to_owned()),
        disabled,
        mark: match id {
            "hidden" => Some(Mark::Switch(true)),
            "by name" => Some(Mark::Choice(true)),
            "by size" => Some(Mark::Choice(false)),
            _ => None,
        },
    })
}

fn menus() -> Vec<Menu> {
    let more = Menu {
        label: "More".to_owned(),
        entries: vec![item("rename", false)],
    };
    vec![
        Menu {
            label: "File".to_owned(),
            entries: vec![
                item("new", false),
                Entry::Separator,
                item("paste", true),
                Entry::Menu(more),
            ],
        },
        Menu {
            label: "View".to_owned(),
            entries: vec![
                item("hidden", false),
                item("by name", false),
                item("by size", false),
            ],
        },
    ]
}

#[test]
fn the_desktop_gets_the_menus_as_they_were_sent() {
    let mut desktop = Desktop::default();
    let app = desktop.app();
    app.menu.show(&menus()).unwrap();
    assert_eq!(desktop.changed(), menus());
}

#[test]
fn the_app_hears_only_of_what_can_be_picked() {
    let mut desktop = Desktop::default();
    let app = desktop.app();
    app.menu.show(&menus()).unwrap();
    desktop.changed();
    for id in ["paste", "unknown", "rename", "hidden"] {
        desktop.pick(id);
    }
    assert_eq!(app.picked.recv().unwrap(), "rename");
    assert_eq!(app.picked.recv().unwrap(), "hidden");
}

#[test]
fn the_menus_go_with_the_app() {
    let mut desktop = Desktop::default();
    let app = desktop.app();
    app.menu.show(&menus()).unwrap();
    desktop.changed();
    drop(app);
    assert_eq!(desktop.changed(), []);
}

#[test]
fn text_too_long_for_a_message_is_cut() {
    let mut desktop = Desktop::default();
    let app = desktop.app();
    let long = Menu {
        label: "ž".repeat(4000),
        entries: Vec::new(),
    };
    app.menu.show(&[long]).unwrap();
    assert_eq!(desktop.changed()[0].label, "ž".repeat(512));
}
