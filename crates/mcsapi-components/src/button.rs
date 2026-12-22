//! shadcn's Button.

use egui::{
    Align2, Color32, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, WidgetType,
};

use mcsapi_ui::controls::{ButtonSize, ButtonVariant};

use crate::{Tokens, paint_focus_ring};

fn variant_colors(tokens: &Tokens, variant: ButtonVariant, hovered: bool) -> (Color32, Color32) {
    let dim = |c: Color32| if hovered { c.gamma_multiply(0.9) } else { c };
    match variant {
        ButtonVariant::Default => (dim(tokens.primary), tokens.primary_foreground),
        ButtonVariant::Secondary => (
            if hovered {
                tokens.hover
            } else {
                tokens.secondary
            },
            tokens.foreground,
        ),
        ButtonVariant::Destructive => (dim(tokens.destructive), tokens.destructive_foreground),
        ButtonVariant::Outline | ButtonVariant::Ghost => (
            if hovered {
                tokens.hover
            } else {
                Color32::TRANSPARENT
            },
            tokens.foreground,
        ),
        ButtonVariant::Link => (Color32::TRANSPARENT, tokens.primary),
    }
}

/// shadcn's Button.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use mcsapi_components::{Button, ButtonVariant};
/// if ui.add(Button::new("Delete").variant(ButtonVariant::Destructive)).clicked() {
///     // ...
/// }
/// # });
/// ```
#[must_use = "add it with `ui.add(button)`"]
pub struct Button {
    text: String,
    variant: ButtonVariant,
    size: ButtonSize,
    enabled: bool,
}

impl Button {
    /// A default-variant button labeled `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            enabled: true,
        }
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Disables the button, dimming it and ignoring clicks.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = Tokens::current(ui.ctx());
        let font = tokens.body_font();
        let galley = ui
            .painter()
            .layout_no_wrap(self.text.clone(), font, Color32::PLACEHOLDER);
        let height = self.size.height();
        let width = if self.size == ButtonSize::Icon {
            height
        } else {
            galley.size().x + 2.0 * self.size.padding_x()
        };
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, self.enabled, &self.text));

        if ui.is_rect_visible(rect) {
            let hovered = self.enabled && response.hovered();
            let (fill, mut text_color) = variant_colors(&tokens, self.variant, hovered);
            if !self.enabled {
                text_color = text_color.gamma_multiply(0.5);
            }
            let fill = if self.enabled {
                fill
            } else {
                fill.gamma_multiply(0.5)
            };
            let painter = ui.painter();
            let radius = tokens.control_radius();
            painter.rect_filled(rect, radius, fill);
            if self.variant == ButtonVariant::Outline {
                painter.rect_stroke(rect, radius, tokens.border_stroke(), StrokeKind::Inside);
            }
            let text_rect = Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size());
            if self.variant == ButtonVariant::Link && hovered {
                painter.hline(
                    text_rect.x_range(),
                    text_rect.bottom(),
                    Stroke::new(1.0, text_color),
                );
            }
            painter.galley(text_rect.min, galley, text_color);
            paint_focus_ring(ui, &response, rect, radius);
        }
        response
    }
}
