//! Scripts that restyle the page they run in.

use std::fmt::Write as _;

use crate::{Style, web_css};

/// Encodes `text` as a JavaScript string literal that is also safe inside an
/// HTML `<script>` element.
fn js_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003c"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A self-contained script that restyles the page it runs in.
///
/// It adds one `<style id="x2mcsapi">` element, keeps it last in `<head>` so
/// later page styles do not override it, and also styles open shadow roots
/// that support constructable stylesheets. Running it again replaces the
/// earlier style instead of stacking copies.
#[must_use]
pub fn inject_script(style: &Style) -> String {
    format!(
        r#"(() => {{
  "use strict";
  const css = {css};
  const id = "x2mcsapi";
  const sheet = typeof CSSStyleSheet === "function" && "replaceSync" in CSSStyleSheet.prototype
    ? new CSSStyleSheet()
    : null;
  if (sheet) sheet.replaceSync(css);
  const adopt = (root) => {{
    if (sheet && root && root.adoptedStyleSheets && !root.adoptedStyleSheets.includes(sheet)) {{
      root.adoptedStyleSheets = [...root.adoptedStyleSheets, sheet];
    }}
  }};
  const apply = () => {{
    const head = document.head || document.documentElement;
    if (!head) return;
    let el = document.getElementById(id);
    if (!el) {{
      el = document.createElement("style");
      el.id = id;
    }}
    if (el.textContent !== css) el.textContent = css;
    if (head.lastElementChild !== el) head.appendChild(el);
  }};
  const walk = (node) => {{
    if (node.shadowRoot) adopt(node.shadowRoot);
    if (node.querySelectorAll) node.querySelectorAll("*").forEach((child) => {{
      if (child.shadowRoot) adopt(child.shadowRoot);
    }});
  }};
  apply();
  if (document.documentElement) walk(document.documentElement);
  if (window.__x2mcsapiObserver) window.__x2mcsapiObserver.disconnect();
  const observer = new MutationObserver((records) => {{
    apply();
    for (const record of records) record.addedNodes.forEach(walk);
  }});
  observer.observe(document.documentElement || document, {{ childList: true, subtree: true }});
  window.__x2mcsapiObserver = observer;
}})();
"#,
        css = js_string(&web_css(style))
    )
}

/// [`inject_script`] wrapped as a userscript that runs on every page at
/// document start.
#[must_use]
pub fn userscript(style: &Style) -> String {
    format!(
        "// ==UserScript==\n\
         // @name        x2mcsapi\n\
         // @description Restyles pages to match the mcsapi desktop theme\n\
         // @match       *://*/*\n\
         // @match       file:///*\n\
         // @run-at      document-start\n\
         // @grant       none\n\
         // ==/UserScript==\n\n{}",
        inject_script(style)
    )
}
