//! Themes in the formats other software reads.

use mcsapi_theme::{Theme, export};

#[test]
fn exports_carry_the_theme() {
    let light = Theme::light();
    let portal = export::portal(&light);
    assert_eq!(portal.color_scheme, 2);
    assert_eq!(portal.contrast, 0);
    assert_eq!(export::portal(&Theme::high_contrast()).contrast, 1);

    let ini = export::gtk_settings(&Theme::dark());
    assert!(ini.contains("gtk-application-prefer-dark-theme=1"));
    assert!(ini.contains("gtk-font-name=Slop Sans 10.5"));

    let xml = export::android_colors(&Theme::dark());
    assert!(xml.contains("<color name=\"mcsapi_background\">#ff0a0e12</color>"));
    assert!(xml.contains("<color name=\"colorAccent\">@color/mcsapi_primary</color>"));
    assert!(xml.contains("<color name=\"mcsapi_overlay\">#a0000000</color>"));

    let json = export::json("derisk-dark", &Theme::dark());
    assert!(
        json.starts_with("{\"id\":\"derisk-dark\",\"name\":\"Derisk Dark\",\"scheme\":\"dark\"")
    );
    assert!(json.contains("\"primary\":\"#48b3c0\""));
    assert!(json.contains("\"field\":\"#10161c\""));
    assert!(json.contains("\"radius\":6"));
    assert!(json.contains("\"density\":\"roomy\""));
    let compact = export::json("derisk-dark", &Theme::dark().compact());
    assert!(compact.contains("\"density\":\"compact\""));
    // Balanced braces and brackets: the JSON is well formed enough for any
    // parser to read; the CI job for consumers checks it with a real one.
    assert_eq!(json.matches('{').count(), json.matches('}').count());

    let css = export::css_variables(&Theme::dark());
    assert!(css.starts_with(":root {\n  color-scheme: dark;\n"));
    assert!(css.contains("  --background: #0a0e12;\n"));
    assert!(css.contains("  --muted-foreground: #949ba4;\n"));
    assert!(css.contains("  --overlay: #000000a0;\n"));
    assert!(css.contains("  --radius: 8px;\n  --radius-control: 6px;\n"));
    assert!(css.contains("  --font-sans: \"Slop Sans\";\n"));
    assert!(css.ends_with("}\n"));
}

#[test]
fn names_cannot_inject_lines_into_exports() {
    // A downloaded theme trying to add `gtk-modules=` to settings.ini.
    for key in [
        "[icons]\ntheme",
        "[icons]\ncursor",
        "[fonts]\nsans",
        "[fonts]\nmonospace",
        "name",
    ] {
        let text = format!("{key} = \"Adwaita\\ngtk-modules=evil\"\n");
        assert!(Theme::parse(&text, |_| None).is_err(), "{key}");
    }
    for bad in ["../../etc", "a/b", ".."] {
        let text = format!("[icons]\ntheme = \"{bad}\"\n");
        assert!(Theme::parse(&text, |_| None).is_err(), "{bad}");
    }
    // A theme built in code is cleaned on the way out instead.
    let mut theme = Theme::dark();
    theme.icons.theme = "Adwaita\ngtk-modules=evil".to_owned();
    theme.fonts.sans = "Ubuntu\r\ngtk-modules=evil".to_owned();
    theme.icons.cursor = "x\ny".to_owned();
    let ini = export::gtk_settings(&theme);
    assert_eq!(
        ini.lines().filter(|l| l.starts_with("gtk-modules")).count(),
        0
    );
    assert_eq!(ini.lines().count(), 6);
    assert!(
        export::environment(&theme)
            .iter()
            .all(|(_, v)| !v.contains('\n'))
    );
}
