use boiler_firmware::Terms;
use eframe::egui::{
    Atom, Color32, Frame, Label, Margin, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo,
    pos2, vec2,
};

use super::theme::{
    BRICK, CARAMEL, CREAM, EDGE, ESPRESSO, MUTED, SAGE, TEAL, TEXT, Tone, WELL, at_right, button, icon_shapes, mono,
    mono_bold, mono_bold_font, semibold, tint,
};
use super::{App, LogKind, setup};

pub fn show(app: &mut App, ui: &mut Ui) {
    if ui.available_width() >= 1230.0 {
        ui.horizontal(|ui| {
            title(app, ui);
            at_right(ui, |ui| {
                speed_selector(app, ui);
                reset(app, ui);
                preheat(app, ui);
                play_pause(app, ui);
                setup_toggle(app, ui);
            });
        });
    } else {
        ui.horizontal(|ui| title(app, ui));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            setup_toggle(app, ui);
            play_pause(app, ui);
            preheat(app, ui);
            reset(app, ui);
            speed_selector(app, ui);
        });
    }
}

fn title(app: &App, ui: &mut Ui) {
    let (icon, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
    ui.painter().rect(icon, 8.0, tint(CARAMEL, 0.15), Stroke::new(1.0, tint(CARAMEL, 0.4)), StrokeKind::Inside);
    ui.painter().extend(icon_shapes(icon.shrink(5.0), Stroke::new(1.6, CARAMEL)));
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.add(Label::new(semibold("Embassy Espresso Boiler PID Simulator", 17.0, CREAM)).extend());
        ui.add(Label::new(mono("RP2040 no_std Async Runtime (embassy-executor)", 11.0, MUTED)).extend());
    });
    ui.add_space(6.0);
    status_badge(app, ui);
}

fn status_word(app: &App) -> (&'static str, Color32) {
    let status = app.sim.status();
    let error = status.target_c - app.sim.plant().boiler_c as f32;
    if status.cutoff_latched {
        ("SAFETY CUTOFF", BRICK)
    } else if error > 1.0 {
        ("HEATING", CARAMEL)
    } else if error < -1.0 && status.terms != Terms::default() {
        ("COOLING", TEAL)
    } else {
        ("READY", SAGE)
    }
}

fn status_badge(app: &App, ui: &mut Ui) {
    let (word, color) = status_word(app);
    let galley = ui.painter().layout_no_wrap(word.into(), mono_bold_font(12.0), color);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 36.0, 28.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, word));
    let painter = ui.painter();
    painter.rect(rect, 14.0, tint(color, 0.15), Stroke::new(1.0, tint(color, 0.4)), StrokeKind::Inside);
    let pulse = if app.running { 0.7 + 0.3 * (app.sim.elapsed_s() as f32 * 3.0).cos() } else { 1.0 };
    painter.circle_filled(rect.left_center() + vec2(14.0, 0.0), 4.0, tint(color, pulse));
    painter.galley(pos2(rect.left() + 24.0, rect.center().y - galley.size().y / 2.0), galley, color);
}

fn play_pause(app: &mut App, ui: &mut Ui) {
    let (icon, label): (fn(&Painter, Pos2), _) =
        if app.running { (pause_icon, "Pause") } else { (play_icon, "Resume") };
    let icon = Atom::paint(vec2(14.0, 10.0), move |ui, args| icon(ui.painter(), args.rect.center()));
    if button(ui, (icon, semibold(label, 12.5, TEXT)), Tone::Neutral).clicked() {
        app.running = !app.running;
    }
}

// The fonts have no ⏸ glyph.
fn pause_icon(painter: &Painter, center: Pos2) {
    for x in [-2.5, 2.5] {
        painter.rect_filled(Rect::from_center_size(center + vec2(x, 0.0), vec2(2.5, 9.0)), 0.5, CARAMEL);
    }
}

fn play_icon(painter: &Painter, center: Pos2) {
    let triangle = [vec2(-3.5, -5.0), vec2(5.0, 0.0), vec2(-3.5, 5.0)].map(|offset| center + offset);
    painter.add(Shape::convex_polygon(triangle.to_vec(), CARAMEL, Stroke::NONE));
}

fn setup_toggle(app: &mut App, ui: &mut Ui) {
    if button(ui, semibold(setup::TITLE, 12.5, ESPRESSO), Tone::Primary).clicked() {
        app.setup.open = !app.setup.open;
    }
}

fn preheat(app: &mut App, ui: &mut Ui) {
    if button(ui, semibold("Preheat (90°C)", 12.5, TEXT), Tone::Neutral).clicked() {
        app.sim.preheat();
        app.note(LogKind::Ok, "Quick preheat applied: boiler temperature set to 90.0°C");
    }
}

fn reset(app: &mut App, ui: &mut Ui) {
    let ambient_c = app.sim.plant().spec.ambient_c;
    if button(ui, semibold(format!("Reset ({ambient_c:.0}°C)"), 12.5, TEXT), Tone::Neutral).clicked() {
        app.sim.reset();
        app.info(&format!("System reset complete (ambient {ambient_c:.1}°C)"));
    }
}

fn speed_selector(app: &mut App, ui: &mut Ui) {
    Frame::new().fill(WELL).stroke(Stroke::new(1.0, EDGE)).corner_radius(8.0).inner_margin(Margin::same(2)).show(
        ui,
        |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.spacing_mut().button_padding = vec2(10.0, 4.0);
            ui.visuals_mut().selection.bg_fill = tint(CARAMEL, 0.25);
            let mut speeds = [1, 2, 5];
            if ui.layout().prefer_right_to_left() {
                speeds.reverse();
            }
            for speed in speeds {
                let selected = app.speed == speed;
                let text = mono_bold(format!("{speed}x"), 12.0, if selected { CARAMEL } else { MUTED });
                if ui.selectable_label(selected, text).clicked() {
                    app.speed = speed;
                }
            }
        },
    );
}
