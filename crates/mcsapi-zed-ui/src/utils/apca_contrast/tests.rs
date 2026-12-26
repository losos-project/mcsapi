//! Tests for the APCA contrast and for the adjusted colors.

use gpui::Hsla;

use super::{APCAConstants, apca_contrast, ensure_minimum_contrast, srgb_to_y};

fn hsla(h: f32, s: f32, l: f32, a: f32) -> Hsla {
    Hsla { h, s, l, a }
}

fn hsla_from_hex(hex: u32) -> Hsla {
    gpui::rgb(hex).into()
}

#[test]
fn test_apca_contrast() {
    // Test black text on white background (should be positive)
    let black = hsla(0.0, 0.0, 0.0, 1.0);
    let white = hsla(0.0, 0.0, 1.0, 1.0);
    let contrast = apca_contrast(black, white);
    assert!(
        contrast > 100.0,
        "Black on white should have high positive contrast, got {contrast}"
    );

    // Test white text on black background (should be negative)
    let contrast_reversed = apca_contrast(white, black);
    assert!(
        contrast_reversed < -100.0,
        "White on black should have high negative contrast, got {contrast_reversed}"
    );

    // Same color should have zero contrast
    let gray = hsla(0.0, 0.0, 0.5, 1.0);
    let contrast_same = apca_contrast(gray, gray);
    assert!(
        contrast_same.abs() < 1.0,
        "Same color should have near-zero contrast, got {contrast_same}"
    );

    // APCA is NOT commutative - polarity matters
    assert!(
        (contrast + contrast_reversed).abs() > 1.0,
        "APCA should not be commutative"
    );
}

#[test]
fn test_srgb_to_y() {
    let constants = APCAConstants::default();

    // Test known Y values
    let black = hsla(0.0, 0.0, 0.0, 1.0);
    let y_black = srgb_to_y(black, &constants);
    assert!(
        y_black.abs() < 0.001,
        "Black should have Y near 0, got {y_black}"
    );

    let white = hsla(0.0, 0.0, 1.0, 1.0);
    let y_white = srgb_to_y(white, &constants);
    assert!(
        (y_white - 1.0).abs() < 0.001,
        "White should have Y near 1, got {y_white}"
    );
}

#[test]
fn test_srgb_to_y_nan_issue() {
    let dark_red = hsla_from_hex(0x5f_0000);
    let y_dark_red = srgb_to_y(dark_red, &APCAConstants::default());
    assert!(!y_dark_red.is_nan());
}

#[test]
fn test_ensure_minimum_contrast() {
    let white_bg = hsla(0.0, 0.0, 1.0, 1.0);
    let light_gray = hsla(0.0, 0.0, 0.9, 1.0);

    // Light gray on white has poor contrast
    let initial_contrast = apca_contrast(light_gray, white_bg).abs();
    assert!(
        initial_contrast < 15.0,
        "Initial contrast should be low, got {initial_contrast}"
    );

    // Should be adjusted to black for better contrast (using APCA Lc 45 as minimum)
    let adjusted = ensure_minimum_contrast(light_gray, white_bg, 45.0);
    assert_eq!(adjusted, hsla(0.0, 0.0, 0.0, light_gray.a)); // Should be black, alpha preserved

    // Test with dark background
    let black_bg = hsla(0.0, 0.0, 0.0, 1.0);
    let dark_gray = hsla(0.0, 0.0, 0.1, 1.0);

    // Dark gray on black has poor contrast
    let initial_contrast = apca_contrast(dark_gray, black_bg).abs();
    assert!(
        initial_contrast < 15.0,
        "Initial contrast should be low, got {initial_contrast}"
    );

    // Should be adjusted to white for better contrast
    let adjusted = ensure_minimum_contrast(dark_gray, black_bg, 45.0);
    assert_eq!(adjusted, hsla(0.0, 0.0, 1.0, 1.0)); // Should be white

    // Test when contrast is already sufficient
    let black = hsla(0.0, 0.0, 0.0, 1.0);
    let adjusted = ensure_minimum_contrast(black, white_bg, 45.0);
    assert_eq!(adjusted, black); // Should remain unchanged
}

#[test]
fn test_one_light_theme_exact_colors() {
    // Test with exact colors from One Light theme
    // terminal.background and terminal.ansi.white are both #fafafaff
    let fafafa = hsla_from_hex(0xfa_fafa);

    // They should be identical
    let bg = fafafa;
    let fg = fafafa;

    // Contrast should be 0 (no contrast)
    let contrast = apca_contrast(fg, bg);
    assert!(
        contrast.abs() < 1.0,
        "Same color should have near-zero APCA contrast, got {contrast}"
    );

    // With minimum APCA contrast of 15 (very low, but detectable), it should adjust
    let adjusted = ensure_minimum_contrast(fg, bg, 15.0);
    // The new algorithm preserves colors, so we just need to check contrast
    let new_contrast = apca_contrast(adjusted, bg).abs();
    assert!(
        new_contrast >= 15.0,
        "Adjusted contrast {new_contrast} should be >= 15.0"
    );

    // The adjusted color should have sufficient contrast
    let new_contrast = apca_contrast(adjusted, bg).abs();
    assert!(
        new_contrast >= 15.0,
        "Adjusted APCA contrast {new_contrast} should be >= 15.0"
    );
}
