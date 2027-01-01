use mcsapi_theme::Color;
use x2mcsapi::{Geometry, Style, Theme};

#[test]
fn every_target_uses_the_shell_theme() {
    let style = Style::default();
    let p = style.palette();
    // Default shell background is rgb(10, 14, 18).
    assert_eq!(p.background.to_string(), "#0a0e12");
    assert!(x2mcsapi::web_css(&style).contains("--x2mcsapi-background: #0a0e12;"));
    assert!(
        x2mcsapi::gtk_css(&style).contains("@define-color window_bg_color rgba(10, 14, 18, 1);")
    );
    assert!(x2mcsapi::qt_stylesheet(&style).contains("background-color: rgba(10, 14, 18, 1);"));
}

#[test]
fn a_theme_change_reaches_every_target() {
    let style = Style::from_spec(&Theme::dark().with_accent(Color::rgb(0x12, 0xb4, 0x56)));
    assert_ne!(style.tokens, Theme::dark().tokens());
    assert!(x2mcsapi::web_css(&style).contains("--x2mcsapi-primary: #12b456;"));
    assert!(x2mcsapi::inject_script(&style).contains("#12b456"));
    assert!(
        x2mcsapi::gtk_css(&style).contains("@define-color accent_bg_color rgba(18, 180, 86, 1);")
    );
    assert!(x2mcsapi::qt_stylesheet(&style).contains("rgba(18, 180, 86, 1)"));
}

#[test]
fn style_is_read_from_the_components() {
    let style = Style::default();
    assert_eq!(style.tokens, Theme::dark().tokens());
    // The sizes mcsapi-components-gpui's button, field and card have.
    let sizes = Geometry {
        control_height: 36.0,
        control_padding_x: 16.0,
        small_control_height: 32.0,
        small_padding_x: 12.0,
        input_padding_x: 12.0,
        input_padding_y: 8.0,
        card_padding: 16.0,
        control_radius: 6.0,
        card_radius: 8.0,
        border_width: 1.0,
        ring_width: 2.0,
    };
    assert_eq!(style.geometry, sizes);
    assert_eq!(style.fonts.proportional[0], "Slop Sans");
    assert_eq!(style.fonts.weight, 400);
    assert_eq!(style.fonts.monospace[0], "Hack");
    assert!((style.fonts.body_size - 14.0).abs() < f32::EPSILON);
    assert!(style.fonts.proportional.contains(&"Noto Emoji".to_owned()));
    assert_eq!(style.fonts.proportional.last().unwrap(), "sans-serif");
}

#[test]
fn a_token_change_reaches_every_target() {
    let style = Style::from_spec(&Theme {
        radius: 9,
        ..Theme::dark()
    });
    assert!((style.geometry.card_radius - 11.0).abs() < f32::EPSILON);
    assert!(x2mcsapi::web_css(&style).contains("--x2mcsapi-radius: 9px;"));
    assert!(x2mcsapi::gtk_css(&style).contains("border-radius: 9px;"));
    assert!(x2mcsapi::qt_stylesheet(&style).contains("border-radius: 9px;"));
}

#[test]
fn script_embeds_css_as_a_safe_string() {
    let script = x2mcsapi::inject_script(&Style::default());
    // The CSS is one string literal: no raw newlines or closing tags leak out.
    let line = script
        .lines()
        .find(|line| line.trim_start().starts_with("const css = "))
        .expect("css literal");
    assert!(line.trim_end().ends_with("\";"));
    assert!(!script.contains("</"));
    assert!(line.contains(r#"\"Slop Sans\""#));
}

#[test]
fn userscript_runs_at_document_start() {
    let script = x2mcsapi::userscript(&Style::default());
    assert!(script.starts_with("// ==UserScript=="));
    assert!(script.contains("@run-at      document-start"));
}

#[test]
fn css_braces_balance() {
    let style = Style::default();
    for (path, text) in x2mcsapi::targets(&style) {
        if std::path::Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "js")
        {
            continue;
        }
        let open = text.matches('{').count();
        let close = text.matches('}').count();
        assert_eq!(open, close, "{path}");
    }
}

#[test]
fn install_writes_a_gtk_theme_directory() {
    let dir = std::env::temp_dir().join(format!("x2mcsapi-test-{}", std::process::id()));
    let written = x2mcsapi::install(&Style::default(), &dir).unwrap();
    assert_eq!(written.len(), 9);
    for version in ["gtk-3.0", "gtk-4.0"] {
        let css =
            std::fs::read_to_string(dir.join("themes/x2mcsapi").join(version).join("gtk.css"))
                .unwrap();
        assert!(css.contains("@define-color theme_bg_color"));
    }
    std::fs::remove_dir_all(dir).unwrap();
}
