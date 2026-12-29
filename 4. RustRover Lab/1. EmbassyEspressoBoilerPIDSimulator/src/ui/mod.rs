mod chart;
mod controls;
mod header;
mod licenses;
mod monitor;
mod schematic;
mod setup;
mod telemetry;
#[cfg(test)]
mod tests;
mod theme;

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use boiler_firmware::Gains;
use eframe::egui::{
    self, CentralPanel, Color32, Frame, Margin, Panel, Rect, ScrollArea, Sense, Ui, pos2, text::LayoutJob, vec2,
};
pub use theme::window_icon;

use crate::sim::{Level, Simulator};
use theme::{EDGE, WELL};

const GAP: f32 = 16.0;
const MAX_WIDTH: f32 = 1600.0;
const WIDE: f32 = 1200.0;
const TWO_COLUMNS: f32 = 800.0;
const MIN_CHART_HEIGHT: f32 = 280.0;
const STACKED_CHART_HEIGHT: f32 = 360.0;
const SCHEMATIC_HEIGHT: f32 = 280.0;
const LOG_LIMIT: usize = 300;
const FRAME_TIME: Duration = Duration::from_millis(16);
/// Longest gap to catch up on after the window stalls.
const MAX_CATCH_UP: Duration = Duration::from_millis(250);
/// How long a task shows as ACTIVE after waking.
const FLASH_S: [f32; 3] = [0.12, 0.14, 0.25];
/// Cards flicker if this is shorter than the 200 ms sensor period.
const GLOW_S: f32 = 0.6;

#[derive(Clone, Copy, PartialEq)]
enum LogKind {
    Ok,
    Firmware(Level),
}

#[derive(Clone, Copy, Default)]
struct Activity {
    polls: u64,
    flash_s: f32,
    glow: f32,
}

pub struct App {
    sim: Simulator,
    running: bool,
    speed: u32,
    gains: Gains,
    setup: setup::SetupPanel,
    licenses_open: bool,
    last_frame: Instant,
    activity: [Activity; 3],
    log: VecDeque<Arc<LayoutJob>>,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        theme::install(ctx);
        let mut app = Self {
            sim: Simulator::new(),
            running: true,
            speed: 1,
            gains: Gains::default(),
            setup: setup::SetupPanel::default(),
            licenses_open: false,
            last_frame: Instant::now(),
            activity: [Activity::default(); 3],
            log: VecDeque::new(),
        };
        app.note(LogKind::Ok, "Embassy Executor booted (RP2040, no_std)");
        app.info("Tasks spawned: temp_sensor_task, pid_heater_task, mode_switch_task");
        app
    }

    fn note(&mut self, kind: LogKind, text: &str) {
        if self.log.len() == LOG_LIMIT {
            self.log.pop_front();
        }
        self.log.push_back(Arc::new(monitor::log_line(self.sim.elapsed_s(), kind, text)));
    }

    fn info(&mut self, text: &str) {
        self.note(LogKind::Firmware(Level::Info), text);
    }

    fn tick(&mut self, real: Duration) {
        self.setup.poll();
        let virtual_time = if self.running { real.min(MAX_CATCH_UP) * self.speed } else { Duration::ZERO };
        self.sim.advance(virtual_time);
        for (level, text) in self.sim.take_logs() {
            self.note(LogKind::Firmware(level), &text);
        }
        let real_s = real.as_secs_f32();
        for ((task, polls), hold_s) in self.activity.iter_mut().zip(self.sim.task_polls()).zip(FLASH_S) {
            task.flash_s = if polls != task.polls { hold_s } else { (task.flash_s - real_s).max(0.0) };
            task.glow = if task.flash_s > 0.0 { 1.0 } else { (task.glow - real_s / GLOW_S).max(0.0) };
            task.polls = polls;
        }
    }

    fn dashboard(&mut self, ui: &mut Ui, viewport_height: f32) {
        let width = (ui.available_width() - GAP * 2.0).min(MAX_WIDTH);
        let origin = pos2(ui.max_rect().center().x - width / 2.0, ui.cursor().top() + GAP);
        let cards = if width >= WIDE { wide_layout(width, viewport_height) } else { stacked_layout(width) };
        let mut bottom = origin.y;
        for (card, rect) in cards {
            let rect = rect.translate(origin.to_vec2());
            bottom = bottom.max(rect.bottom());
            self.card(ui, rect, card);
        }
        ui.allocate_exact_size(vec2(ui.available_width(), bottom + GAP - ui.cursor().top()), Sense::hover());
    }

    fn card(&mut self, ui: &mut Ui, rect: Rect, card: Card) {
        match card {
            Card::Chart => theme::panel(ui, "chart", rect, |ui| telemetry::chart_card(self, ui)),
            Card::Telemetry => theme::panel(ui, "telemetry", rect, |ui| telemetry::readouts_card(self, ui)),
            Card::Schematic => theme::panel(ui, "schematic", rect, |ui| telemetry::schematic_card(self, ui)),
            Card::Inputs => theme::panel(ui, "inputs", rect, |ui| controls::inputs_card(self, ui)),
            Card::Gains => theme::panel(ui, "gains", rect, |ui| controls::gains_card(self, ui)),
            Card::Tasks => theme::panel(ui, "tasks", rect, |ui| monitor::tasks_card(self, ui)),
            Card::Log => theme::panel(ui, "log", rect, |ui| monitor::log_card(self, ui)),
        }
    }
}

enum Card {
    Chart,
    Telemetry,
    Schematic,
    Inputs,
    Gains,
    Tasks,
    Log,
}

fn at(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(width, height))
}

fn wide_layout(width: f32, viewport_height: f32) -> [(Card, Rect); 7] {
    let left = (width - GAP) * 2.0 / 3.0;
    let readouts = (left - GAP) * 7.0 / 12.0;
    let tasks = (width - GAP) * 7.0 / 12.0;
    let right_x = left + GAP;
    let top = (viewport_height - monitor::LOG_HEIGHT - GAP * 3.0)
        .max(MIN_CHART_HEIGHT + GAP + telemetry::HEIGHT)
        .max(controls::INPUTS_HEIGHT + GAP + controls::GAINS_HEIGHT);
    let chart = top - GAP - telemetry::HEIGHT;
    let gains_y = controls::INPUTS_HEIGHT + GAP;
    let bottom_y = top + GAP;
    [
        (Card::Chart, at(0.0, 0.0, left, chart)),
        (Card::Telemetry, at(0.0, chart + GAP, readouts, telemetry::HEIGHT)),
        (Card::Schematic, at(readouts + GAP, chart + GAP, left - GAP - readouts, telemetry::HEIGHT)),
        (Card::Inputs, at(right_x, 0.0, width - right_x, controls::INPUTS_HEIGHT)),
        (Card::Gains, at(right_x, gains_y, width - right_x, top - gains_y)),
        (Card::Tasks, at(0.0, bottom_y, tasks, monitor::LOG_HEIGHT)),
        (Card::Log, at(tasks + GAP, bottom_y, width - tasks - GAP, monitor::LOG_HEIGHT)),
    ]
}

fn stacked_layout(width: f32) -> [(Card, Rect); 7] {
    let mut y = 0.0;
    let mut row = |height: f32| {
        let top = y;
        y += height + GAP;
        at(0.0, top, width, height)
    };
    let chart = row(STACKED_CHART_HEIGHT);
    let mut pair = |first: f32, second: f32| {
        if width < TWO_COLUMNS {
            return [row(first), row(second)];
        }
        let both = row(first.max(second));
        let half = (width - GAP) / 2.0;
        [both.with_max_x(half), both.with_min_x(half + GAP)]
    };
    let [telemetry, schematic] = pair(telemetry::HEIGHT, SCHEMATIC_HEIGHT);
    let [inputs, gains] = pair(controls::INPUTS_HEIGHT, controls::GAINS_HEIGHT);
    let tasks = row(monitor::tasks_height(width));
    let log = row(monitor::LOG_HEIGHT);
    [
        (Card::Chart, chart),
        (Card::Telemetry, telemetry),
        (Card::Schematic, schematic),
        (Card::Inputs, inputs),
        (Card::Gains, gains),
        (Card::Tasks, tasks),
        (Card::Log, log),
    ]
}

impl eframe::App for App {
    // Unlike `ui`, also called while minimized.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        self.tick(now - self.last_frame);
        self.last_frame = now;
        if self.running || self.activity.iter().any(|task| task.glow > 0.0) {
            ctx.request_repaint_after(FRAME_TIME);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        theme::paint_background(ui.painter(), ui.max_rect());
        let header = Frame::new().inner_margin(Margin::symmetric(16, 12));
        let header =
            Panel::top("header").frame(header).show_separator_line(false).show(ui, |ui| header::show(self, ui));
        let edge = header.response.rect;
        ui.painter().hline(edge.x_range(), edge.bottom(), (1.0, theme::tint(EDGE, 0.8)));
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let height = ui.available_height();
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.dashboard(ui, height));
        });
        setup::show(self, ui.ctx());
        licenses::show(ui.ctx(), &mut self.licenses_open);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::to_normalized_gamma_f32(WELL)
    }
}
