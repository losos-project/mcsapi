//! Tests for the icons and the text of key bindings.

use gpui::Keystroke;

use super::{key::icon_for_key, text::keystroke_text};
use crate::PlatformStyle;

#[test]
fn test_backspace_and_delete_have_distinct_icons() {
    for platform_style in [
        PlatformStyle::Mac,
        PlatformStyle::Linux,
        PlatformStyle::Windows,
    ] {
        let backspace = icon_for_key("backspace", platform_style);
        let delete = icon_for_key("delete", platform_style);
        assert!(backspace.is_some());
        assert!(delete.is_some());
        assert_ne!(backspace, delete);
    }
}

#[test]
fn test_text_for_keystroke() {
    let keystroke = Keystroke::parse("cmd-c").unwrap();
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Mac,
            false
        ),
        "Command-C".to_string()
    );
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Linux,
            false
        ),
        "Super-C".to_string()
    );
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Windows,
            false
        ),
        "Win-C".to_string()
    );

    let keystroke = Keystroke::parse("ctrl-alt-delete").unwrap();
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Mac,
            false
        ),
        "Control-Option-Delete".to_string()
    );
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Linux,
            false
        ),
        "Ctrl-Alt-Delete".to_string()
    );
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Windows,
            false
        ),
        "Ctrl-Alt-Delete".to_string()
    );

    let keystroke = Keystroke::parse("shift-pageup").unwrap();
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Mac,
            false
        ),
        "Shift-PageUp".to_string()
    );
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Linux,
            false,
        ),
        "Shift-PageUp".to_string()
    );
    assert_eq!(
        keystroke_text(
            &keystroke.modifiers,
            &keystroke.key,
            PlatformStyle::Windows,
            false
        ),
        "Shift-PageUp".to_string()
    );
}
