//! Cards, alerts and loading states.

use std::f32::consts::TAU;

use egui::{
    CornerRadius, FontId, Frame, InnerResponse, Margin, Pos2, Response, RichText, Sense, Shape,
    Stroke, Ui, Vec2, Widget, WidgetInfo, WidgetType, vec2,
};

use mcsapi_ui::controls::AlertVariant;

use crate::Tokens;

/// shadcn's Card: a bordered surface with an optional header and footer.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use mcsapi_components::{Button, Card};
/// Card::new()
///     .title("Create project")
///     .description("Deploy your new project in one click.")
///     .show(ui, |ui| ui.label("Body"));
/// # });
/// ```
#[derive(Default)]
#[must_use = "draw it with `card.show(ui, ...)`"]
pub struct Card {
    title: Option<String>,
    description: Option<String>,
}

impl Card {
    /// A card with no header.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the header title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the header description, shown under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Draws the card with `content` as its body.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let tokens = Tokens::current(ui.ctx());
        Frame::new()
            .fill(tokens.card)
            .stroke(tokens.border_stroke())
            .corner_radius(tokens.card_radius())
            // The web interface's cards are dense: rows sit 16 px in.
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if let Some(title) = &self.title {
                    ui.label(
                        RichText::new(title)
                            .font(FontId::proportional(16.0))
                            .strong()
                            .color(tokens.foreground),
                    );
                }
                if let Some(description) = &self.description {
                    ui.label(
                        RichText::new(description)
                            .font(tokens.body_font())
                            .color(tokens.muted_foreground),
                    );
                }
                if self.title.is_some() || self.description.is_some() {
                    ui.add_space(18.0);
                }
                content(ui)
            })
    }
}

/// shadcn's Alert: a callout with a title and description.
#[must_use = "add it with `ui.add(alert)`"]
pub struct Alert {
    title: String,
    description: Option<String>,
    variant: AlertVariant,
}

impl Alert {
    /// A default alert titled `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: AlertVariant::Default,
        }
    }

    /// Sets the description under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Widget for Alert {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = Tokens::current(ui.ctx());
        let (title_color, body_color) = match self.variant {
            AlertVariant::Default => (tokens.foreground, tokens.muted_foreground),
            AlertVariant::Destructive => {
                (tokens.destructive, tokens.destructive.gamma_multiply(0.9))
            }
        };
        let response = Frame::new()
            .fill(tokens.card)
            .stroke(tokens.border_stroke())
            .corner_radius(tokens.card_radius())
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(
                    RichText::new(&self.title)
                        .font(tokens.body_font())
                        .strong()
                        .color(title_color),
                );
                if let Some(description) = &self.description {
                    ui.label(
                        RichText::new(description)
                            .font(tokens.body_font())
                            .color(body_color),
                    );
                }
            })
            .response;
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &self.title));
        response
    }
}

/// shadcn's Spinner: a rotating arc.
#[must_use = "add it with `ui.add(spinner)`"]
pub struct Spinner {
    size: f32,
}

impl Spinner {
    /// A 16 pt spinner.
    pub fn new() -> Self {
        Self { size: 16.0 }
    }

    /// Sets the diameter in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = Tokens::current(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::ProgressIndicator, true, "Loading"));
        if ui.is_rect_visible(rect) {
            let start = (ui.input(|input| input.time) * 4.0) as f32;
            let radius = self.size / 2.0 - 1.5;
            let points: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let angle = start + i as f32 / 24.0 * TAU * 0.75;
                    rect.center() + radius * Vec2::angled(angle)
                })
                .collect();
            ui.painter().add(Shape::line(
                points,
                Stroke::new(2.0, tokens.muted_foreground),
            ));
            ui.ctx().request_repaint();
        }
        response
    }
}

/// shadcn's Progress: a horizontal bar filled to `value` in `0.0..=1.0`.
#[must_use = "add it with `ui.add(progress)`"]
pub struct Progress {
    value: f32,
    width: Option<f32>,
}

impl Progress {
    /// A bar filled to `value`, clamped to `0.0..=1.0`.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            width: None,
        }
    }

    /// Sets the width; the default is the available width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for Progress {
    fn ui(self, ui: &mut Ui) -> Response {
        let tokens = Tokens::current(ui.ctx());
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let (rect, response) = ui.allocate_exact_size(vec2(width, 8.0), Sense::hover());
        response.widget_info(|| {
            let mut info = WidgetInfo::new(WidgetType::ProgressIndicator);
            info.value = Some(f64::from(self.value));
            info
        });
        let radius = CornerRadius::same(u8::MAX);
        let painter = ui.painter();
        painter.rect_filled(rect, radius, tokens.muted);
        let mut fill = rect;
        fill.set_width(rect.width() * self.value);
        if self.value > 0.0 {
            painter.rect_filled(fill, radius, tokens.primary);
        }
        response
    }
}
