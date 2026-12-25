//! Tests for what a single-line highlighted label does with control characters.
#![cfg(feature = "gpui")]

use ui::{HighlightedLabel, LabelCommon};

#[test]
fn test_single_line_replaces_control_characters() {
    let label = HighlightedLabel::new("a\nb\rc\td", Vec::new()).single_line();
    assert_eq!(label.text(), "a⏎b␍c␉d");
}

#[test]
fn test_single_line_moves_highlights_with_the_text() {
    // Highlighting "a" and "b" in "a\tb": "b" sits at byte 2 before the
    // replacement and at byte 4 after it, the stand-in being three bytes.
    let label = HighlightedLabel::new("a\tb", vec![0, 2]).single_line();
    assert_eq!(label.text(), "a␉b");
    assert_eq!(label.highlight_indices(), &[0, 4]);
}

#[test]
fn test_single_line_keeps_highlights_on_character_boundaries() {
    // Highlighting every character of a name full of control characters is
    // what would panic while building the highlight ranges if the offsets
    // were left pointing into the old text.
    let text = "a\tb\nc\rd";
    let indices: Vec<usize> = text.char_indices().map(|(ix, _)| ix).collect();
    let label = HighlightedLabel::new(text, indices).single_line();
    for index in label.highlight_indices() {
        assert!(
            label.text().is_char_boundary(*index),
            "index {index} is not a boundary of {:?}",
            label.text(),
        );
    }
}

#[test]
fn test_single_line_leaves_printable_text_alone() {
    let label = HighlightedLabel::new("main.rs", vec![0, 5]).single_line();
    assert_eq!(label.text(), "main.rs");
    assert_eq!(label.highlight_indices(), &[0, 5]);
}

#[test]
fn test_replacement_only_happens_on_single_line() {
    // Multi-line labels are a legitimate use, so nothing is substituted
    // unless the caller asked for a single line.
    let label = HighlightedLabel::new("a\nb", vec![0]);
    assert_eq!(label.text(), "a\nb");
}
