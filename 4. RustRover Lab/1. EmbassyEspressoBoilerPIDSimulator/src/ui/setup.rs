use std::ops::RangeInclusive;

use boiler_firmware::Gains;
use eframe::egui::{
    Color32, Context, DragValue, Grid, Id, Label, ScrollArea, Slider, Stroke, Ui, Window, emath::Numeric, pos2, vec2,
};

use super::theme::{
    BRICK, CARAMEL, COCOA, CREAM, EDGE, ESPRESSO, MUTED, TEXT, Tone, at_right, full_width_button, mono, mono_bold,
    sans, semibold, slider_style, text_button, window_frame,
};
use super::{App, licenses};
use crate::sim::{Calculated, Calculator, Report, Setup};

pub const TITLE: &str = "Options & Calculate";
const OPTIONS_WIDTH: f32 = 400.0;
const RESULTS_WIDTH: f32 = 370.0;

#[derive(Default)]
pub struct SetupPanel {
    pub open: bool,
    pub setup: Setup,
    applied: Setup,
    calculator: Option<Calculator>,
    pub latest: Option<Calculated>,
    previous: Option<Calculated>,
}

impl SetupPanel {
    pub fn poll(&mut self) {
        if let Some(result) = self.calculator.as_mut().and_then(Calculator::poll) {
            self.previous = self.latest.replace(result);
        }
    }

    fn calculate(&mut self, ctx: &Context, gains: Gains) {
        let ctx = ctx.clone();
        let calculator = self.calculator.get_or_insert_with(|| Calculator::new(move || ctx.request_repaint()));
        calculator.start(self.setup, gains);
    }

    fn running(&self) -> bool {
        self.calculator.as_ref().is_some_and(Calculator::running)
    }
}

pub fn show(app: &mut App, ctx: &Context) {
    let screen = ctx.content_rect();
    let side_by_side = screen.width() >= OPTIONS_WIDTH + RESULTS_WIDTH + 90.0;
    let mut open = app.setup.open;
    Window::new(semibold(TITLE, 14.0, CREAM))
        .id(Id::unique("setup"))
        .open(&mut open)
        .collapsible(false)
        .auto_sized()
        .default_pos(pos2(screen.right() - if side_by_side { 850.0 } else { 440.0 }, 72.0))
        .frame(window_frame())
        .show(ctx, |ui| {
            ScrollArea::vertical().max_height(screen.height() - 150.0).show(ui, |ui| {
                if side_by_side {
                    ui.horizontal_top(|ui| {
                        column(ui, OPTIONS_WIDTH, |ui| options(app, ui));
                        ui.add_space(12.0);
                        let divider = ui.cursor().left();
                        ui.add_space(12.0);
                        let results = column(ui, RESULTS_WIDTH, |ui| results(app, ui));
                        ui.painter().vline(divider, results, Stroke::new(1.0, EDGE));
                    });
                } else {
                    let width = OPTIONS_WIDTH.min(screen.width() - 80.0);
                    column(ui, width, |ui| options(app, ui));
                    ui.add_space(16.0);
                    column(ui, width, |ui| results(app, ui));
                }
            });
        });
    app.setup.open = open;

    // Applying mid-drag would reset the integral on every setpoint change.
    if app.setup.setup != app.setup.applied && !ctx.input(|input| input.pointer.any_down()) {
        app.setup.applied = app.setup.setup;
        app.sim.apply(&app.setup.applied);
    }
}

fn column(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) -> eframe::egui::Rangef {
    ui.vertical(|ui| {
        ui.set_width(width);
        add(ui);
    })
    .response
    .rect
    .y_range()
}

fn options(app: &mut App, ui: &mut Ui) {
    let Setup { spec, setpoints, shot_s } = &mut app.setup.setup;
    heading(ui, "Boiler");
    option(ui, "Heater power", " W", 300.0..=3000.0, 50.0, 0, &mut spec.heater_w);
    option(ui, "Water volume", " mL", 50.0..=2000.0, 10.0, 0, &mut spec.water_ml);
    option(ui, "Brass body mass", " kg", 0.2..=5.0, 0.1, 1, &mut spec.body_kg);
    option(ui, "Heat loss", " W/K", 0.5..=10.0, 0.1, 1, &mut spec.loss_w_per_k);
    option(ui, "Ambient / inlet water", " °C", 5.0..=40.0, 1.0, 0, &mut spec.ambient_c);
    heading(ui, "Setpoints");
    option(ui, "Brew target", " °C", 80.0..=100.0, 0.5, 1, &mut setpoints.brew_c);
    option(ui, "Steam target", " °C", 110.0..=140.0, 0.5, 1, &mut setpoints.steam_c);
    heading(ui, "Espresso shot");
    option(ui, "Water flow", " mL/s", 0.5..=6.0, 0.1, 1, &mut spec.shot_ml_per_s);
    option(ui, "Duration (calculation)", " s", 5.0..=60.0, 1.0, 0, shot_s);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add(Label::new(sans("Options apply to the live simulation right away.", 11.0, MUTED)).wrap());
    });
    ui.horizontal(|ui| {
        if text_button(ui, "Restore Default Options", CARAMEL).clicked() {
            app.setup.setup = Setup::default();
        }
        at_right(ui, |ui| {
            if text_button(ui, licenses::TITLE, MUTED).clicked() {
                app.licenses_open = true;
            }
        });
    });
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(semibold(text, 13.0, CREAM));
}

fn option<N: Numeric>(
    ui: &mut Ui,
    name: &str,
    unit: &str,
    range: RangeInclusive<N>,
    step: f64,
    decimals: usize,
    value: &mut N,
) {
    ui.horizontal(|ui| {
        let label = ui.scope(|ui| {
            ui.set_min_width(148.0);
            ui.set_max_width(148.0);
            ui.label(sans(name, 12.0, TEXT))
        });
        slider_style(ui, 5.0);
        ui.visuals_mut().widgets.inactive.weak_bg_fill = COCOA;
        ui.spacing_mut().slider_width = (ui.available_width() - 100.0).max(60.0);
        ui.add(Slider::new(value, range.clone()).step_by(step).show_value(false).trailing_fill(true))
            .labelled_by(label.inner.id);
        ui.spacing_mut().interact_size.x = 84.0;
        ui.spacing_mut().button_padding = vec2(6.0, 3.0);
        ui.style_mut().drag_value_text_style = eframe::egui::TextStyle::Monospace;
        ui.add(
            DragValue::new(value)
                .range(range)
                .speed(step)
                .fixed_decimals(decimals)
                .suffix(unit)
                .update_while_editing(false),
        )
        .accessible_name(format!("{name} value"));
    });
}

fn results(app: &mut App, ui: &mut Ui) {
    heading(ui, "Calculation");
    ui.add(
        Label::new(sans(
            "Runs the same firmware from a cold start: heat up, hold 5 min, pull a shot, recover, switch to steam.",
            11.0,
            MUTED,
        ))
        .wrap(),
    );
    let Gains { kp, ki, kd } = app.gains;
    ui.label(mono(format!("Kp {kp:.1}  Ki {ki:.2}  Kd {kd:.1}"), 11.5, TEXT));
    ui.add_space(2.0);

    let running = app.setup.running();
    let caption = if running { "Calculating..." } else { "Calculate" };
    if full_width_button(ui, semibold(caption, 13.0, ESPRESSO), Tone::Primary, !running, 36.0).clicked() {
        app.setup.calculate(ui.ctx(), app.gains);
    }
    ui.add_space(4.0);

    let Some(latest) = app.setup.latest else {
        ui.label(sans("Press Calculate to see the results here.", 12.0, MUTED));
        return;
    };
    results_table(ui, &latest, app.setup.previous.as_ref());
    ui.add_space(4.0);
    if latest.report.cutoff_tripped {
        note(ui, "Safety cutoff tripped: the boiler reached 145°C. Lower the steam target or the gains.", BRICK);
    }
    if latest.report.heat_up_s.is_none() {
        note(ui, "The heater cannot reach the brew target. Raise heater power or reduce heat loss.", BRICK);
    }
    if (latest.setup, latest.gains) != (app.setup.setup, app.gains) {
        note(ui, "Options or gains changed. Calculate again to update.", CARAMEL);
    }
}

fn note(ui: &mut Ui, text: &str, color: Color32) {
    ui.add(Label::new(sans(text, 11.5, color)).wrap());
}

fn results_table(ui: &mut Ui, latest: &Calculated, previous: Option<&Calculated>) {
    Grid::new("results").num_columns(3).spacing(vec2(14.0, 7.0)).show(ui, |ui| {
        ui.label(mono("", 11.0, MUTED));
        ui.label(mono("Result", 11.0, MUTED));
        ui.label(mono(if previous.is_some() { "Previous" } else { "" }, 11.0, MUTED));
        ui.end_row();
        let old = previous.map(|previous| rows(&previous.report));
        for (index, (name, value)) in rows(&latest.report).into_iter().enumerate() {
            ui.label(sans(name, 12.0, TEXT));
            let color = if value == NOT_REACHED || value == TRIPPED { BRICK } else { CREAM };
            ui.label(mono_bold(value, 12.0, color));
            ui.label(mono(old.as_ref().map_or("", |old| &old[index].1), 12.0, MUTED));
            ui.end_row();
        }
    });
}

const NOT_REACHED: &str = "Not reached";
const TRIPPED: &str = "TRIPPED";

fn rows(report: &Report) -> [(&'static str, String); 10] {
    let time = |seconds: Option<f64>| seconds.map_or(NOT_REACHED.into(), duration_text);
    [
        ("Heat-up to brew target", time(report.heat_up_s)),
        ("Heat-up energy", report.heat_up_wh.map_or(NOT_REACHED.into(), |wh| format!("{wh:.1} Wh"))),
        ("Overshoot", format!("{:.2} °C", report.overshoot_c)),
        ("Settled within ±0.5 °C", time(report.settle_s)),
        ("Steady-state error", format!("{:+.2} °C", (report.steady_error_c * 100.0).round() / 100.0 + 0.0)),
        ("Power to hold", format!("{:.0} W", report.hold_w)),
        ("Shot temperature drop", format!("{:.2} °C", report.shot_drop_c)),
        ("Recovery after shot", time(report.recovery_s)),
        ("Brew to steam", time(report.to_steam_s)),
        ("Safety cutoff", if report.cutoff_tripped { TRIPPED } else { "Not tripped" }.into()),
    ]
}

fn duration_text(seconds: f64) -> String {
    if seconds < 100.0 {
        format!("{seconds:.1} s")
    } else {
        let whole = seconds.round() as u64;
        format!("{} min {:02} s", whole / 60, whole % 60)
    }
}
