use eframe::egui::{
    Align, Color32, Label, Layout, Margin, Rect, ScrollArea, Stroke, StrokeKind, TextFormat, Ui, UiBuilder,
    text::LayoutJob, vec2,
};

use super::theme::{
    BRICK, CARAMEL, CARD, CREAM, EDGE, MUTED, SAGE, TEAL, TEXT, WELL, at_right, badge, mix, mono, mono_bold, mono_font,
    sans, semibold, text_button, tint, well,
};
use super::{App, LogKind, chart};
use crate::sim::Level;

pub const LOG_HEIGHT: f32 = 178.0;
const TASKS_HEIGHT: f32 = 170.0;
const TASKS_STACKED_HEIGHT: f32 = 398.0;

const CARD_GAP: f32 = 12.0;

struct Task {
    name: &'static str,
    waits_on: &'static str,
    does: &'static str,
}

const TASKS: [Task; 3] = [
    Task { name: "temp_sensor_task", waits_on: "Ticker::every(200ms)", does: "Samples NTC → BOILER_TEMP.signal()" },
    Task {
        name: "pid_heater_task",
        waits_on: "BOILER_TEMP.wait().await",
        does: "PID + 1000ms Slow PWM + 145°C Cutoff",
    },
    Task { name: "mode_switch_task", waits_on: "wait_for_falling_edge()", does: "GPIO Interrupt + 50ms Debounce" },
];

fn tasks_fit_in_row(card_width: f32) -> bool {
    card_width >= 760.0
}

pub fn tasks_height(card_width: f32) -> f32 {
    if tasks_fit_in_row(card_width) { TASKS_HEIGHT } else { TASKS_STACKED_HEIGHT }
}

pub fn tasks_card(app: &App, ui: &mut Ui) {
    let in_row = tasks_fit_in_row(ui.available_width() + 32.0);
    let status = app.sim.status();
    ui.horizontal(|ui| {
        ui.label(semibold("Embassy Async Tasks & Signal Monitor", 14.0, CREAM));
        if in_row {
            signals(app, ui, Layout::right_to_left(Align::Center));
        }
    });
    if !in_row {
        signals(app, ui, Layout::left_to_right(Align::Center));
    }
    ui.add_space(4.0);

    let area = ui.available_rect_before_wrap();
    let size = if in_row {
        vec2((area.width() - CARD_GAP * 2.0) / 3.0, area.height())
    } else {
        vec2(area.width(), (area.height() - CARD_GAP * 2.0) / 3.0)
    };
    for (index, (task, activity)) in TASKS.iter().zip(app.activity).enumerate() {
        let step = if in_row { vec2(size.x + CARD_GAP, 0.0) } else { vec2(0.0, size.y + CARD_GAP) };
        let rect = Rect::from_min_size(area.min + step * index as f32, size);
        let (state, color) = if index == 1 && status.cutoff_latched {
            ("FAULT", BRICK)
        } else if activity.flash_s > 0.0 {
            ("ACTIVE", SAGE)
        } else {
            ("SLEEP (WFI)", MUTED)
        };
        let glow = if color == BRICK { (BRICK, 1.0) } else { (SAGE, activity.glow) };
        task_card(ui, rect, task, (state, color), glow, activity.polls);
    }
}

fn signals(app: &App, ui: &mut Ui, layout: Layout) {
    let target = app.sim.status().target_c;
    let boiler = app.sim.plant().boiler_c;
    let mut items =
        [("BOILER_TEMP:", format!("{boiler:.1}°C"), CARAMEL), ("TARGET_TEMP:", format!("{target:.1}°C"), TEAL)];
    if layout.prefer_right_to_left() {
        items.reverse();
    }
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 24.0), layout, |ui| {
        for (name, value, color) in items {
            well(tint(color, 0.3)).corner_radius(4.0).inner_margin(Margin::symmetric(8, 3)).show(ui, |ui| {
                ui.label(mono_bold(format!("{name} {value}"), 11.0, color));
            });
        }
    });
}

fn task_card(
    ui: &mut Ui,
    rect: Rect,
    task: &Task,
    (state, color): (&str, Color32),
    (light, strength): (Color32, f32),
    polls: u64,
) {
    let fill = mix(WELL, mix(WELL, light, 0.13), strength);
    let edge = mix(EDGE, mix(CARD, light, 0.6), strength);
    ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    let mut card = ui.new_child(UiBuilder::new().id_salt(task.name).max_rect(rect.shrink(12.0)));
    let ui = &mut card;
    ui.spacing_mut().item_spacing.y = 5.0;
    ui.horizontal(|ui| {
        ui.add(Label::new(mono_bold(task.name, 12.0, TEXT)).extend());
        at_right(ui, |ui| badge(ui, state, 10.0, color));
    });
    ui.add(Label::new(mono(task.waits_on, 11.0, MUTED)).truncate());
    ui.add(Label::new(sans(task.does, 11.0, MUTED)).truncate());
    ui.add(Label::new(mono(format!("polled {polls}×"), 10.5, MUTED)).truncate());
}

pub fn log_card(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(mono_bold("defmt Serial Log Console", 13.5, CREAM));
        at_right(ui, |ui| {
            if text_button(ui, "Clear Logs", MUTED).clicked() {
                app.log.clear();
            }
        });
    });
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect(rect, 8.0, WELL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    let mut terminal = ui.new_child(UiBuilder::new().id_salt("terminal").max_rect(rect.shrink2(vec2(10.0, 8.0))));
    ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(&mut terminal, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for line in &app.log {
            ui.add(Label::new(line.clone()).wrap());
        }
    });
}

pub fn log_line(t_s: f64, kind: LogKind, text: &str) -> LayoutJob {
    let (level, color) = match kind {
        LogKind::Ok => ("OK", SAGE),
        LogKind::Firmware(Level::Error | Level::Warn) => ("WARN", BRICK),
        LogKind::Firmware(Level::Info) => ("INFO", TEAL),
        LogKind::Firmware(Level::Debug | Level::Trace) => ("DEBUG", MUTED),
    };
    let mut job = LayoutJob::default();
    let mut append = |text: &str, color| job.append(text, 0.0, TextFormat::simple(mono_font(11.0), color));
    append(&format!("[{}] ", chart::clock_text(t_s)), MUTED);
    append(&format!("{level:<5} "), color);
    append(text, TEXT);
    job
}
