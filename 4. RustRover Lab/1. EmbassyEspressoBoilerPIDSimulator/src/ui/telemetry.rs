use boiler_firmware::PWM_WINDOW;
use eframe::egui::{Align, Color32, Layout, Margin, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::theme::{
    BRICK, CARAMEL, COCOA, CREAM, EDGE, MUTED, SAGE, TEAL, TEXT, WELL, at_right, badge, label_at, mono, mono_bold,
    sans, semibold, tint, well,
};
use super::{App, chart, schematic};

pub const HEIGHT: f32 = 292.0;

enum Key {
    Line,
    Dashed,
    Area,
}

pub fn chart_card(app: &App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(semibold("Real-Time Thermal & SSR Duty Telemetry", 14.0, CREAM));
        well(EDGE)
            .corner_radius(4.0)
            .inner_margin(Margin::symmetric(8, 2))
            .show(ui, |ui| ui.label(mono(format!("T+{}", chart::clock_text(app.sim.elapsed_s())), 12.0, MUTED)));
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let wide = ui.available_width() > 560.0;
        for (key, color, long, short) in [
            (Key::Line, CARAMEL, "Boiler Temp (°C)", "Boiler"),
            (Key::Dashed, TEAL, "Target Setpoint", "Target"),
            (Key::Dashed, BRICK, "Safety Cutoff (145°C)", "Cutoff 145°"),
            (Key::Area, SAGE, "SSR Duty (%)", "Duty %"),
        ] {
            let (rect, _) = ui.allocate_exact_size(vec2(14.0, 12.0), Sense::hover());
            let (x, y) = (rect.x_range(), rect.center().y);
            match key {
                Key::Line => drop(ui.painter().hline(x, y, Stroke::new(2.0, color))),
                Key::Dashed => {
                    ui.painter().hline(x.min..=x.min + 5.0, y, Stroke::new(1.5, color));
                    ui.painter().hline(x.max - 5.0..=x.max, y, Stroke::new(1.5, color));
                }
                Key::Area => {
                    let swatch = Rect::from_center_size(rect.center(), vec2(11.0, 11.0));
                    ui.painter().rect(
                        swatch,
                        2.0,
                        tint(color, 0.3),
                        Stroke::new(1.0, tint(color, 0.6)),
                        StrokeKind::Inside,
                    );
                }
            }
            ui.label(mono(if wide { long } else { short }, 11.0, TEXT));
            ui.add_space(8.0);
        }
    });
    ui.add_space(2.0);
    chart::show(ui, &app.sim, ui.available_height());
}

pub fn readouts_card(app: &App, ui: &mut Ui) {
    let status = app.sim.status();
    let boiler_c = app.sim.plant().boiler_c as f32;
    let (ssr_text, ssr_color) = if status.cutoff_latched {
        ("CUTOFF", BRICK)
    } else if status.ssr_on {
        ("HIGH", CARAMEL)
    } else {
        ("LOW", MUTED)
    };
    let awake = app.activity.iter().any(|task| task.flash_s > 0.0);
    let (cpu_text, cpu_color) = if awake { ("ACTIVE", SAGE) } else { ("WFI SLEEP", MUTED) };

    let gap = 8.0;
    let tile = (ui.available_width() - gap * 4.0) / 5.0;
    let value_size = if tile >= 88.0 { 16.0 } else { 12.5 };
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
    for (index, (name, value, color, key)) in [
        ("Boiler Temp", format!("{boiler_c:.1}°C"), CREAM, Some(CARAMEL)),
        ("Target Temp", format!("{:.1}°C", status.target_c), CREAM, Some(TEAL)),
        ("PID Duty", format!("{:.1}%", status.duty * 100.0), CREAM, Some(SAGE)),
        ("SSR State", ssr_text.into(), ssr_color, None),
        ("CPU State", cpu_text.into(), cpu_color, None),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = Rect::from_min_size(row.min + vec2(index as f32 * (tile + gap), 0.0), vec2(tile, row.height()));
        ui.painter().rect(rect, 8.0, WELL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        let padding = if tile >= 88.0 { 10.0 } else { 6.0 };
        let size = if name == "CPU State" { 11.5 } else { value_size };
        let line =
            |y: f32, height: f32| Rect::from_min_size(rect.min + vec2(padding, y), vec2(tile - padding * 2.0, height));
        let left = Layout::left_to_right(Align::Center);
        if let Some(key) = key {
            let bar = Rect::from_min_size(rect.left_top() + vec2(padding, 0.0), vec2(18.0, 2.5));
            ui.painter().rect_filled(bar, 1.0, key);
        }
        label_at(ui, line(8.0, 14.0), left, sans(name, if tile >= 78.0 { 11.0 } else { 9.5 }, MUTED));
        label_at(ui, line(27.0, 22.0), left, mono_bold(value, size, color));
    }

    ui.add_space(8.0);
    pwm_window(app, ui, ssr_text, ssr_color);
    ui.add_space(8.0);

    let error = status.target_c - boiler_c;
    ui.horizontal(|ui| {
        ui.label(semibold("PID Output Composition", 12.0, MUTED));
        at_right(ui, |ui| ui.label(mono(format!("Err: {error:+.1}°C"), 11.5, MUTED)));
    });
    for (name, value) in [("P", status.terms.p), ("I", status.terms.i), ("D", status.terms.d)] {
        term_bar(ui, name, value);
    }
}

fn pwm_window(app: &App, ui: &mut Ui, ssr_text: &str, ssr_color: Color32) {
    let status = app.sim.status();
    let window_ms = PWM_WINDOW.as_millis() as f32;
    let phase_ms = app.sim.pwm_phase_ms();
    well(EDGE).inner_margin(12.0).show(ui, |ui| {
        let roomy = ui.available_width() > 400.0;
        ui.horizontal(|ui| {
            ui.label(semibold(if roomy { "SSR (PIN_15) Slow PWM" } else { "PIN_15 PWM" }, 12.0, TEXT));
            badge(ui, ssr_text, 10.5, ssr_color);
            let on_ms = (status.duty * window_ms).round();
            let text = if roomy {
                format!("{phase_ms:.0} / {window_ms:.0} ms (ON: {on_ms:.0}ms)")
            } else {
                format!("ON: {on_ms:.0}ms")
            };
            at_right(ui, |ui| ui.label(mono(text, 11.0, MUTED)));
        });
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 12.0), Sense::hover());
        let part = |fraction: f32| Rect::from_min_size(bar.min, vec2(bar.width() * fraction, bar.height()));
        let painter = ui.painter();
        painter.rect(bar, 6.0, COCOA, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        painter.rect_filled(part(status.duty), 6.0, tint(CARAMEL, 0.3));
        let elapsed = part(phase_ms / window_ms).shrink2(vec2(0.0, 4.0));
        painter.rect_filled(elapsed, 2.0, if status.ssr_on { CARAMEL } else { MUTED });
        if status.duty > 0.0 {
            painter.vline(part(status.duty).right().min(bar.right() - 1.0), bar.y_range(), Stroke::new(1.5, CARAMEL));
        }
    });
}

fn term_bar(ui: &mut Ui, name: &str, value: f32) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    let slot = |x: f32, width: f32| Rect::from_min_size(pos2(x, row.top()), vec2(width, row.height()));
    label_at(ui, slot(row.left(), 20.0), Layout::left_to_right(Align::Center), mono_bold(name, 12.0, TEXT));
    let track =
        Rect::from_x_y_ranges(row.left() + 24.0..=row.right() - 66.0, row.center().y - 4.0..=row.center().y + 4.0);
    ui.painter().rect(track, 4.0, WELL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    let share = (value.abs() / 100.0).min(1.0);
    if share > 0.0 {
        let fill = Rect::from_min_size(track.min, vec2((track.width() * share).max(2.0), track.height()));
        ui.painter().rect_filled(fill, 4.0, CARAMEL);
    }
    // `+ 0.0` keeps small negatives from showing as "-0.0".
    let rounded = (value * 10.0).round() / 10.0 + 0.0;
    let number = mono(format!("{rounded:+.1}"), 12.0, TEXT);
    label_at(ui, slot(row.right() - 62.0, 62.0), Layout::right_to_left(Align::Center), number);
}

pub fn schematic_card(app: &App, ui: &mut Ui) {
    let plant = app.sim.plant();
    ui.horizontal(|ui| {
        let roomy = ui.available_width() > 330.0;
        ui.label(semibold(if roomy { "Boiler Thermal Cross-Section" } else { "Boiler Cross-Section" }, 12.0, TEXT));
        at_right(ui, |ui| {
            ui.label(mono(
                format!("{}: {:.1}°C", if roomy { "Heater Coil" } else { "Coil" }, plant.coil_c),
                11.0,
                MUTED,
            ))
        });
    });
    schematic::show(ui, &app.sim, ui.available_height() - 30.0);
    let line = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), line, Stroke::new(1.0, EDGE));
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(mono(format!("Ambient: {:.1}°C", plant.spec.ambient_c), 11.0, MUTED));
        let load = match (plant.shot, plant.overheat_fault) {
            (false, false) => "Idle",
            (true, false) => "Shot Inflow",
            (false, true) => "Overheat Fault",
            (true, true) => "Shot + Fault",
        };
        at_right(ui, |ui| ui.label(mono(format!("Load: {load}"), 11.0, MUTED)));
    });
}
