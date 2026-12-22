//! The shadcn/ui-style widgets a compositor's egui chrome still draws with.
//!
//! Apps use `mcsapi-components-gpui`. Every widget here reads its colors from
//! [`Tokens`], derived from the shell [`Theme`](mcsapi_ui::Theme); install
//! them once per frame, then add the widgets like any egui one.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod button;
mod display;
mod fonts;
mod overlay;
mod tokens;

pub use button::Button;
pub use display::{Alert, Card, Progress, Spinner};
pub use fonts::install_fonts;
pub use mcsapi_ui::controls::{AlertVariant, ButtonSize, ButtonVariant};
pub use overlay::NativeDialog;
pub use tokens::Tokens;

/// Draws shadcn's focus ring around `rect` while `response` has keyboard focus.
fn paint_focus_ring(
    ui: &egui::Ui,
    response: &egui::Response,
    rect: egui::Rect,
    radius: egui::CornerRadius,
) {
    if response.has_focus() {
        let tokens = Tokens::current(ui.ctx());
        ui.painter().rect_stroke(
            rect,
            radius,
            tokens.ring_stroke(),
            egui::StrokeKind::Outside,
        );
    }
}
