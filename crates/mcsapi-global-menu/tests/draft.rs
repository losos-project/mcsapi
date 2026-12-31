//! Menus put together from what an app sends.

use mcsapi_global_menu::{Draft, Entry, Item, Menu, Mistake};

fn item(id: &str) -> Item {
    Item {
        id: id.to_owned(),
        label: id.to_uppercase(),
        ..Item::default()
    }
}

fn menu(label: &str, entries: Vec<Entry>) -> Menu {
    Menu {
        label: label.to_owned(),
        entries,
    }
}

#[test]
fn menus_nest_and_keep_their_order() {
    let mut draft = Draft::default();
    draft.open("File".to_owned()).unwrap();
    draft.item(item("new")).unwrap();
    draft.open("Open with".to_owned()).unwrap();
    draft.item(item("editor")).unwrap();
    draft.close().unwrap();
    draft.separator().unwrap();
    draft.item(item("trash")).unwrap();
    draft.close().unwrap();
    draft.open("View".to_owned()).unwrap();
    draft.close().unwrap();
    let inner = menu("Open with", vec![Entry::Item(item("editor"))]);
    let file = menu(
        "File",
        vec![
            Entry::Item(item("new")),
            Entry::Menu(inner),
            Entry::Separator,
            Entry::Item(item("trash")),
        ],
    );
    assert_eq!(draft.finish().unwrap(), [file, menu("View", Vec::new())]);
    assert_eq!(draft.finish().unwrap(), [], "the next one starts empty");
}

#[test]
fn what_is_not_in_pairs_is_refused() {
    let mut draft = Draft::default();
    assert_eq!(draft.item(item("loose")), Err(Mistake::Unbalanced));
    assert_eq!(draft.separator(), Err(Mistake::Unbalanced));
    assert_eq!(draft.close(), Err(Mistake::Unbalanced));
    draft.open("File".to_owned()).unwrap();
    assert_eq!(draft.finish(), Err(Mistake::Unbalanced));
}

#[test]
fn menus_have_limits() {
    let mut deep = Draft::default();
    for _ in 0..8 {
        deep.open("In".to_owned()).unwrap();
    }
    assert_eq!(deep.open("In".to_owned()), Err(Mistake::TooLarge));
    let mut long = Draft::default();
    long.open("File".to_owned()).unwrap();
    for _ in 1..4096 {
        long.separator().unwrap();
    }
    assert_eq!(long.separator(), Err(Mistake::TooLarge));
}

#[test]
fn only_what_can_be_picked_is_offered() {
    let off = Item {
        disabled: true,
        ..item("paste")
    };
    let inner = menu("More", vec![Entry::Item(item("rename"))]);
    let edit = menu("Edit", vec![Entry::Item(off), Entry::Menu(inner)]);
    assert!(edit.offers("rename"));
    assert!(!edit.offers("paste"));
    assert!(!edit.offers("copy"));
}
