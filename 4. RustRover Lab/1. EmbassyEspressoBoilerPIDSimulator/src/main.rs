#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod sim;
mod ui;

use eframe::egui::ViewportBuilder;

const TITLE: &str = "Embassy Espresso Boiler PID Simulator";

fn main() -> eframe::Result {
    let viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([1440.0, 960.0])
        .with_min_inner_size([640.0, 480.0])
        .with_icon(ui::window_icon());
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(ui::App::new(&cc.egui_ctx)))))
}
