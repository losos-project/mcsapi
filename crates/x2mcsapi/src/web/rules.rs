//! The rules for web content, the same for every theme.

/// Text, code and links.
pub(super) fn text() -> &'static str {
    r"html, body {
  background: var(--x2mcsapi-background) !important;
  color: var(--x2mcsapi-foreground) !important;
  font-family: var(--x2mcsapi-font) !important;
  font-weight: var(--x2mcsapi-font-weight);
  font-size: var(--x2mcsapi-font-size);
}
code, pre, kbd, samp {
  font-family: var(--x2mcsapi-mono) !important;
  font-size: var(--x2mcsapi-mono-size);
  background: var(--x2mcsapi-muted) !important;
  border-radius: var(--x2mcsapi-radius);
}
small {
  font-size: var(--x2mcsapi-small-font-size);
  color: var(--x2mcsapi-muted-foreground) !important;
}
::selection {
  background: var(--x2mcsapi-selection) !important;
  color: var(--x2mcsapi-foreground) !important;
}
a, a:visited {
  color: var(--x2mcsapi-primary) !important;
}
"
}

/// Buttons and fields.
pub(super) fn controls() -> &'static str {
    r#"button, [role="button"], input[type="button"], input[type="reset"], select {
  background: var(--x2mcsapi-secondary) !important;
  color: var(--x2mcsapi-foreground) !important;
  border: none !important;
  border-radius: var(--x2mcsapi-radius) !important;
  min-height: var(--x2mcsapi-control-height);
  padding: 0 var(--x2mcsapi-control-padding-x);
  font: inherit;
}
select {
  padding: 0 var(--x2mcsapi-small-padding-x);
}
button:hover, [role="button"]:hover, input[type="button"]:hover, select:hover {
  background: var(--x2mcsapi-hover) !important;
}
button[type="submit"], input[type="submit"], .primary, [aria-pressed="true"] {
  background: var(--x2mcsapi-primary) !important;
  color: var(--x2mcsapi-primary-foreground) !important;
  border: none !important;
  border-radius: var(--x2mcsapi-radius) !important;
  min-height: var(--x2mcsapi-control-height);
  padding: 0 var(--x2mcsapi-control-padding-x);
}
button[type="submit"]:hover, input[type="submit"]:hover, .primary:hover {
  background: var(--x2mcsapi-primary) !important;
  filter: brightness(0.9);
}
.destructive, .danger, [data-variant="destructive"] {
  background: var(--x2mcsapi-destructive) !important;
  color: var(--x2mcsapi-destructive-foreground) !important;
}
input:not([type="button"]):not([type="submit"]):not([type="reset"]):not([type="checkbox"]):not([type="radio"]):not([type="range"]), textarea {
  background: transparent !important;
  color: var(--x2mcsapi-foreground) !important;
  border: var(--x2mcsapi-border-width) solid var(--x2mcsapi-border) !important;
  border-radius: var(--x2mcsapi-radius) !important;
  padding: var(--x2mcsapi-input-padding);
  font: inherit;
}
:focus-visible, input:focus, textarea:focus {
  outline: var(--x2mcsapi-ring-width) solid var(--x2mcsapi-ring) !important;
  outline-offset: 0;
}
input::placeholder, textarea::placeholder {
  color: var(--x2mcsapi-muted-foreground) !important;
}
:disabled {
  opacity: 0.5;
}
"#
}

/// What lies on a page, and the lines on it.
pub(super) fn surfaces() -> &'static str {
    r#"dialog, [role="dialog"], [role="alertdialog"] {
  background: var(--x2mcsapi-background) !important;
  color: var(--x2mcsapi-foreground) !important;
  border: var(--x2mcsapi-border-width) solid var(--x2mcsapi-border) !important;
  border-radius: var(--x2mcsapi-card-radius) !important;
  padding: var(--x2mcsapi-card-padding);
}
dialog::backdrop {
  background: var(--x2mcsapi-overlay);
}
[role="menu"], [role="listbox"], [role="tooltip"], details, fieldset {
  background: var(--x2mcsapi-card) !important;
  color: var(--x2mcsapi-foreground) !important;
  border: var(--x2mcsapi-border-width) solid var(--x2mcsapi-border) !important;
  border-radius: var(--x2mcsapi-card-radius) !important;
}
hr {
  border: none !important;
  border-top: var(--x2mcsapi-border-width) solid var(--x2mcsapi-border) !important;
}
table, th, td {
  border-color: var(--x2mcsapi-border) !important;
}
"#
}
