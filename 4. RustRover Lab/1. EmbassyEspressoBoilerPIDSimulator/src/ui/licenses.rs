use std::sync::LazyLock;

use eframe::egui::{Context, Id, Label, ScrollArea, Window, vec2};

use super::theme::{CREAM, TEXT, mono, semibold, window_frame};

pub const TITLE: &str = "Open-Source Licenses";
const LINE_HEIGHT: f32 = 15.0;

static LINES: LazyLock<Vec<&str>> = LazyLock::new(|| include_str!("../../THIRD-PARTY-NOTICES.txt").lines().collect());

pub fn show(ctx: &Context, open: &mut bool) {
    let screen = ctx.content_rect();
    let size = vec2(640.0, 560.0).min(screen.size() - vec2(48.0, 120.0));
    Window::new(semibold(TITLE, 14.0, CREAM))
        .id(Id::unique("licenses"))
        .open(open)
        .collapsible(false)
        .fixed_size(size)
        .default_pos(screen.center() - size / 2.0 - vec2(16.0, 40.0))
        .frame(window_frame())
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::both().auto_shrink(false).show_rows(ui, LINE_HEIGHT, LINES.len(), |ui, rows| {
                for line in &LINES[rows] {
                    let text = Label::new(mono(*line, 10.5, TEXT)).extend();
                    ui.allocate_ui(vec2(ui.available_width(), LINE_HEIGHT), |ui| {
                        ui.set_min_height(LINE_HEIGHT);
                        ui.add(text)
                    });
                }
            });
        });
}
