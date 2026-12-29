use boiler_firmware::{Gains, Mode};
use eframe::egui::{Align, Align2, Frame, Label, Layout, Rect, Sense, Shape, Slider, Stroke, StrokeKind, Ui, vec2};

use super::App;
use super::theme::{
    BRICK, CARAMEL, CREAM, EDGE, MUTED, SAGE, TEXT, Tone, WELL, at_right, badge, button, full_width_button, mono,
    mono_bold, mono_font, sans, semibold, slider_style, text_button, tint, wide_button,
};
use crate::sim::Level;

pub const INPUTS_HEIGHT: f32 = 302.0;
pub const GAINS_HEIGHT: f32 = 272.0;

pub fn inputs_card(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(semibold("Hardware Inputs & Fault Injection", 14.0, CREAM));
        at_right(ui, |ui| ui.label(mono("GPIO / Load", 11.0, MUTED)));
    });
    ui.spacing_mut().item_spacing.y = 10.0;

    let mode = app.sim.mode();
    let name = if mode == Mode::Steam { "Steam" } else { "Brew" };
    let title = format!("{name} Mode ({:.1}°C)", app.setup.setup.setpoints.target_c(mode));
    let pressed = wide_button(ui, "Toggle brew / steam mode", 58.0, CARAMEL, mode == Mode::Steam, |ui| {
        two_lines(ui, mono("PIN_14 Interrupt (mode_switch_task)", 11.5, MUTED), semibold(title, 14.0, CREAM));
        at_right(ui, toggle_hint);
    });
    if pressed.clicked() {
        app.sim.press_mode_button();
    }

    let shot = app.sim.plant().shot;
    let pulled = wide_button(ui, "Pull espresso shot", 58.0, CARAMEL, shot, |ui| {
        at_right(ui, |ui| {
            let (text, color) = if shot { ("ON", CARAMEL) } else { ("OFF", MUTED) };
            badge(ui, text, 12.0, color);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                two_lines(
                    ui,
                    semibold("Pull Espresso Shot (Cold Water Inflow)", 13.5, TEXT),
                    sans("Increases heat loss to test PID disturbance recovery.", 11.0, MUTED),
                );
            });
        });
    });
    if pulled.clicked() {
        app.sim.set_shot(!shot);
        app.info(if shot {
            "Espresso shot stopped"
        } else {
            "Espresso shot started (cold water inflow thermal load active)"
        });
    }

    fault_box(app, ui);
}

fn fault_box(app: &mut App, ui: &mut Ui) {
    Frame::new()
        .fill(tint(BRICK, 0.05))
        .stroke(Stroke::new(1.0, tint(BRICK, 0.3)))
        .corner_radius(12.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            let fault = app.sim.plant().overheat_fault;
            let row = vec2(ui.available_width(), 38.0);
            ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
                let label = if fault { "Fault ON" } else { "Fault OFF" };
                if button(ui, mono_bold(label, 12.0, BRICK), Tone::Accent(BRICK)).clicked() {
                    app.sim.set_overheat_fault(!fault);
                    if fault {
                        app.info("Overheat fault injection disabled");
                    } else {
                        let text = "Overheat fault injection enabled (simulating thermal runaway)";
                        app.note(super::LogKind::Firmware(Level::Warn), text);
                    }
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    two_lines(
                        ui,
                        semibold("Inject Overheat Fault (>145°C)", 13.5, TEXT),
                        sans("Triggers SAFETY_CUTOFF_C forced SSR shutdown", 11.0, MUTED),
                    );
                });
            });
            let latched = app.sim.status().cutoff_latched;
            let (text, color, tone) = if latched {
                ("Clear Safety Cutoff (Re-enable Heater)", SAGE, Tone::Accent(SAGE))
            } else {
                ("Clear Safety Cutoff (System Nominal)", MUTED, Tone::Neutral)
            };
            if full_width_button(ui, semibold(text, 12.0, color), tone, latched, 34.0).clicked() {
                app.sim.clear_cutoff();
            }
        });
}

fn two_lines(ui: &mut Ui, first: eframe::egui::RichText, second: eframe::egui::RichText) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.add_space(((ui.available_height() - 34.0) / 2.0).max(0.0));
        ui.add(Label::new(first).truncate());
        ui.add(Label::new(second).truncate());
    });
}

// The fonts have no ⇄ glyph.
fn toggle_hint(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(88.0, 28.0), Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, 8.0, WELL, Stroke::new(1.0, tint(CARAMEL, 0.35)), StrokeKind::Inside);
    painter.text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, "Toggle", mono_font(12.0), CARAMEL);
    let center = rect.right_center() - vec2(17.0, 0.0);
    for (y, direction) in [(-3.0, 1.0), (3.0, -1.0)] {
        let tip = center + vec2(6.0 * direction, y);
        let tail = center + vec2(-6.0 * direction, y);
        let head = [tip + vec2(-3.5 * direction, -2.5), tip, tip + vec2(-3.5 * direction, 2.5)];
        ui.painter().line_segment([tail, tip], Stroke::new(1.3, CARAMEL));
        ui.painter().add(Shape::line(head.to_vec(), Stroke::new(1.3, CARAMEL)));
    }
}

pub fn gains_card(app: &mut App, ui: &mut Ui) {
    let before = app.gains;
    ui.horizontal(|ui| {
        ui.label(semibold("PID Gain Live Tuning", 14.0, CREAM));
        at_right(ui, |ui| {
            if text_button(ui, "Restore Defaults", CARAMEL).clicked() {
                app.gains = Gains::default();
                app.info("PID gains restored to defaults (Kp=8.0, Ki=0.20, Kd=1.5)");
            }
        });
    });
    let spare = (ui.available_height() - (GAINS_HEIGHT - 62.0)).max(0.0);
    let gap = 8.0 + (spare / 3.0).min(18.0);
    let Gains { kp, ki, kd } = &mut app.gains;
    for (value, max, step, decimals, name, hint) in [
        (
            kp,
            20.0,
            0.5,
            1,
            "Kp (Proportional Gain)",
            "Faster response when higher, but excessive gain causes overshoot & oscillation.",
        ),
        (
            ki,
            2.0,
            0.05,
            2,
            "Ki (Integral Gain)",
            "Eliminates steady-state error (Anti-windup clamped to -20.0..+20.0).",
        ),
        (kd, 10.0, 0.1, 1, "Kd (Derivative Gain)", "Dampens rapid temperature changes to suppress thermal overshoot."),
    ] {
        ui.add_space(gap);
        ui.spacing_mut().item_spacing.y = 4.0;
        let label = ui
            .horizontal(|ui| {
                let label = ui.label(mono_bold(name, 12.0, TEXT));
                at_right(ui, |ui| ui.label(mono_bold(format!("{value:.decimals$}"), 12.5, CARAMEL)));
                label
            })
            .inner;
        gain_slider(ui, value, max, step).labelled_by(label.id);
        ui.add(Label::new(sans(hint, 11.0, MUTED)).truncate());
    }
    if app.gains != before {
        app.sim.set_gains(app.gains);
    }
}

fn gain_slider(ui: &mut Ui, value: &mut f32, max: f32, step: f64) -> eframe::egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = ui.available_width();
        ui.spacing_mut().interact_size.y = 18.0;
        slider_style(ui, 6.0);
        let response = ui.add(Slider::new(value, 0.0..=max).step_by(step).show_value(false).trailing_fill(true));
        if response.has_focus() {
            let ring = Rect::from_center_size(response.rect.center(), response.rect.size() + vec2(4.0, 2.0));
            ui.painter().rect_stroke(ring, 6.0, Stroke::new(1.0, EDGE), StrokeKind::Outside);
        }
        response
    })
    .inner
}
