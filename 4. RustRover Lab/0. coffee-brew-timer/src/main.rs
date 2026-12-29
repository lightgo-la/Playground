#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod barista;
mod recipe;
mod scene;
mod settings;
mod sound;
mod style;
mod view;

use app::App;
use iced::{Size, window};

const TITLE: &str = "Pour-Over Brew Assistant";

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(TITLE)
        .subscription(App::subscription)
        .theme(|_: &App| style::theme())
        .default_font(style::BODY)
        .window(window::Settings {
            size: Size::new(980.0, 720.0),
            min_size: Some(app::MIN_SIZE),
            icon: window::icon::from_rgba(
                include_bytes!("../assets/icon_32.rgba").to_vec(),
                32,
                32,
            )
            .ok(),
            ..window::Settings::default()
        })
        .run()
}
