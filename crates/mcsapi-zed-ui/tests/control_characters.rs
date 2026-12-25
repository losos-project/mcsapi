//! Tests for the stand-ins that replace control characters.
#![cfg(feature = "gpui")]

use std::borrow::Cow;

use ui::utils::{replace_control_characters, replace_control_characters_remapping_offsets};

#[test]
fn test_printable_text_is_not_reallocated() {
    assert!(matches!(
        replace_control_characters("main.rs"),
        Cow::Borrowed("main.rs")
    ));
    assert!(matches!(replace_control_characters(""), Cow::Borrowed("")));
}

#[test]
fn test_replaces_control_characters() {
    assert_eq!(replace_control_characters("a\nb"), "a⏎b");
    assert_eq!(replace_control_characters("a\rb"), "a␍b");
    assert_eq!(replace_control_characters("a\tb"), "a␉b");
    assert_eq!(replace_control_characters("a\0b"), "a␀b");
    assert_eq!(replace_control_characters("a\x7fb"), "a␡b");
}

#[test]
fn test_replaces_every_occurrence() {
    assert_eq!(replace_control_characters("\r\n\t"), "␍⏎␉");
    assert_eq!(replace_control_characters("a\nb\nc"), "a⏎b⏎c");
}

#[test]
fn test_preserves_non_control_characters() {
    // Multi-byte characters must survive the scan intact, including when
    // they sit next to a character that is replaced.
    assert_eq!(replace_control_characters("é\nü"), "é⏎ü");
    assert_eq!(replace_control_characters("🚀"), "🚀");
    assert_eq!(replace_control_characters("🚀\t🚀"), "🚀␉🚀");
}

#[test]
fn test_character_count_is_preserved() {
    for text in ["a\nb", "\r\n\t", "a\x7fb", "é\nü"] {
        assert_eq!(
            replace_control_characters(text).chars().count(),
            text.chars().count(),
        );
    }
}

#[test]
fn test_leaves_c1_control_characters_alone() {
    // These have no Control Pictures equivalent, so they are passed through.
    assert_eq!(replace_control_characters("a\u{0085}b"), "a\u{0085}b");
}

#[test]
fn test_printable_text_is_left_alone_when_remapping() {
    let mut offsets = vec![0, 3];
    assert_eq!(
        replace_control_characters_remapping_offsets("main.rs", &mut offsets),
        None,
    );
    assert_eq!(offsets, vec![0, 3], "offsets must not move");
}

#[test]
fn test_remaps_offsets_after_a_replacement() {
    // Each stand-in is two bytes wider than what it replaces, so offsets
    // shift by two per replacement that precedes them.
    let mut offsets = vec![0, 1, 2];
    let replaced = replace_control_characters_remapping_offsets("a\tb", &mut offsets).unwrap();
    assert_eq!(replaced, "a␉b");
    assert_eq!(offsets, vec![0, 1, 4]);
}

#[test]
fn test_remaps_offsets_across_several_replacements() {
    let mut offsets = vec![0, 2, 4];
    let replaced = replace_control_characters_remapping_offsets("a\tb\tc", &mut offsets).unwrap();
    assert_eq!(replaced, "a␉b␉c");
    assert_eq!(offsets, vec![0, 4, 8]);
}

#[test]
fn test_remaps_offsets_around_multi_byte_characters() {
    // "é" is already two bytes, so the mapping must count real byte widths
    // rather than assume one byte per character.
    let mut offsets = vec![0, 2, 5];
    let replaced = replace_control_characters_remapping_offsets("é\tü", &mut offsets).unwrap();
    assert_eq!(replaced, "é␉ü");
    assert_eq!(offsets, vec![0, 2, 5 + 2]);
}

#[test]
fn test_remapped_offsets_stay_on_character_boundaries() {
    for text in ["a\nb", "\r\n\t", "é\nü", "🚀\t🚀", "a\x7fb"] {
        let mut offsets: Vec<usize> = text.char_indices().map(|(ix, _)| ix).collect();
        let replaced = replace_control_characters_remapping_offsets(text, &mut offsets).unwrap();
        for offset in offsets {
            assert!(
                replaced.is_char_boundary(offset),
                "offset {offset} is not a boundary of {replaced:?} (from {text:?})",
            );
        }
    }
}

#[test]
fn test_remaps_the_end_offset() {
    // Highlight ranges may end at the very end of the text.
    let mut offsets = vec!["a\tb".len()];
    let replaced = replace_control_characters_remapping_offsets("a\tb", &mut offsets).unwrap();
    assert_eq!(offsets, vec![replaced.len()]);
}

#[test]
fn test_clamps_offsets_past_the_end() {
    let mut offsets = vec![999];
    let replaced = replace_control_characters_remapping_offsets("a\tb", &mut offsets).unwrap();
    assert_eq!(offsets, vec![replaced.len()]);
}

#[test]
fn test_remapping_agrees_with_the_borrowing_variant() {
    for text in ["main.rs", "a\nb", "\r\n\t", "é\nü", "🚀\t🚀"] {
        let remapped = replace_control_characters_remapping_offsets(text, &mut []);
        let borrowed = replace_control_characters(text);
        match remapped {
            Some(replaced) => assert_eq!(replaced, borrowed.as_ref()),
            None => assert!(matches!(borrowed, Cow::Borrowed(_))),
        }
    }
}
