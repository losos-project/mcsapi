use mcsapi_components::*;
use mcsapi_ui::{Theme, egui};

use egui::{Event, PointerButton, Pos2, RawInput, Rect, Ui};

/// Runs one frame of `ui_fn` inside a central panel, with `events` and the clock at `time`.
fn frame(
    ctx: &egui::Context,
    time: f64,
    events: Vec<Event>,
    mut ui_fn: impl FnMut(&mut Ui),
) -> egui::FullOutput {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1024.0, 768.0))),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        Tokens::default().install(ui.ctx());
        ui_fn(ui);
    });
    output.textures_delta.clear();
    output
}

fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

/// Clicks at the center of the rect that `ui_fn` reports on its first frame.
fn click(ctx: &egui::Context, mut ui_fn: impl FnMut(&mut Ui) -> Rect) {
    let mut rect = Rect::NOTHING;
    frame(ctx, 0.0, vec![], |ui| rect = ui_fn(ui));
    let pos = rect.center();
    frame(ctx, 0.1, vec![Event::PointerMoved(pos)], |ui| {
        ui_fn(ui);
    });
    frame(ctx, 0.2, vec![press(pos, true)], |ui| {
        ui_fn(ui);
    });
    frame(ctx, 0.3, vec![press(pos, false)], |ui| {
        ui_fn(ui);
    });
}

#[test]
fn tokens_follow_the_shell_theme() {
    let theme = Theme {
        accent: egui::Color32::from_rgb(1, 2, 3),
        ..Theme::default()
    };
    let tokens = Tokens::from_theme(&theme);
    assert_eq!(tokens.primary, theme.accent);
    assert_eq!(tokens.background, theme.background);
    assert_eq!(tokens.foreground, theme.foreground);

    let ctx = egui::Context::default();
    assert_eq!(Tokens::current(&ctx), Tokens::default());
    tokens.install(&ctx);
    assert_eq!(Tokens::current(&ctx), tokens);
}

#[test]
fn every_component_draws() {
    let ctx = egui::Context::default();
    let mut open = true;
    let output = frame(&ctx, 0.0, vec![], |ui| {
        for variant in [
            ButtonVariant::Default,
            ButtonVariant::Secondary,
            ButtonVariant::Destructive,
            ButtonVariant::Outline,
            ButtonVariant::Ghost,
            ButtonVariant::Link,
        ] {
            ui.add(Button::new("Button").variant(variant));
        }
        ui.add(Button::new("+").size(ButtonSize::Icon).enabled(false));
        Card::new().title("Card").show(ui, |ui| {
            ui.add(Alert::new("Failed").variant(AlertVariant::Destructive));
            ui.add(Progress::new(0.5));
            ui.add(Spinner::new());
        });
        NativeDialog::new("dialog", &mut open, "Dialog").show(ui.ctx(), |ui| ui.label("Hello"));
    });
    assert!(output.shapes.len() > 10);
}

#[test]
fn clicking_a_button_reports_a_click() {
    let ctx = egui::Context::default();
    let mut clicks = 0;
    click(&ctx, |ui| {
        let response = ui.add(Button::new("Save"));
        clicks += usize::from(response.clicked());
        response.rect
    });
    assert_eq!(clicks, 1);

    let ctx = egui::Context::default();
    let mut clicks = 0;
    click(&ctx, |ui| {
        let response = ui.add(Button::new("Save").enabled(false));
        clicks += usize::from(response.clicked());
        response.rect
    });
    assert_eq!(clicks, 0, "disabled buttons ignore clicks");
}

#[test]
fn a_native_dialog_row_answers_enter_and_escape() {
    use mcsapi_ui::dialog::{ActionRole, DialogAction};
    let actions = [
        DialogAction::new("Cancel", ActionRole::Cancel),
        DialogAction::new("Share", ActionRole::Default),
    ];
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    let ctx = egui::Context::default();
    let mut open = true;
    let mut answer = |time, events| {
        let mut answer = None;
        frame(&ctx, time, events, |ui| {
            answer = NativeDialog::new("share", &mut open, "Share the screen?")
                .show(ui.ctx(), |ui| NativeDialog::actions(ui, &actions))
                .flatten();
        });
        answer
    };
    assert_eq!(answer(0.0, vec![]), None, "no answer without input");
    assert_eq!(answer(0.1, vec![key(egui::Key::Enter)]), Some(1));
    assert_eq!(answer(0.2, vec![key(egui::Key::Escape)]), Some(0));
    assert!(
        open,
        "the row answers Escape, so the dialog leaves closing to the app"
    );
}
