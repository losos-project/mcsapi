//! The keys of a text field, in GPUI's test platform.

#![cfg(feature = "gpui")]

use gpui::{Keystroke, TestAppContext};
use mcsapi_components_gpui::bind_text_input_keys;

#[gpui::test]
fn the_clipboard_keys_are_bound(cx: &mut TestAppContext) {
    cx.update(bind_text_input_keys);
    let (keymap, os) = cx.update(|cx| (cx.key_bindings(), cx.platform_info().os));
    for keys in ["secondary-a", "secondary-c", "secondary-v", "secondary-x"] {
        let typed = [Keystroke::parse_with_os(keys, os).expect("a key")];
        let bound = keymap
            .borrow()
            .bindings()
            .any(|binding| binding.match_keystrokes(&typed) == Some(false));
        assert!(bound, "{keys}");
    }
}
