use eframe::egui::{
    Align2, Color32, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

use super::theme::{
    BRICK, CARAMEL, COPPER, CREAM, ICE, MOCHA, MUTED, SAGE, TEXT, WELL, mix, mono_bold_font, mono_font, tint,
};
use crate::sim::Simulator;

const COLD_C: f32 = 25.0;

const VIEW: eframe::egui::Vec2 = vec2(220.0, 195.0);
const COFFEE: Color32 = Color32::from_rgb(0x9c, 0x5a, 0x2a);

struct Canvas<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
}

impl Canvas<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn rect(&self, x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(width, height) * self.scale)
    }

    fn stroke(&self, width: f32, color: Color32) -> Stroke {
        Stroke::new(width * self.scale, color)
    }

    fn line(&self, points: &[(f32, f32)], stroke: Stroke) {
        self.painter.add(Shape::line(points.iter().map(|(x, y)| self.at(*x, *y)).collect(), stroke));
    }

    fn text(&self, x: f32, y: f32, align: Align2, text: &str, size: f32, color: Color32) {
        self.painter.text(self.at(x, y), align, text, mono_font(size * self.scale), color);
    }
}

pub fn show(ui: &mut Ui, sim: &Simulator, height: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let plant = sim.plant();
    let ssr_on = sim.status().ssr_on;
    response.widget_info(|| {
        let heater = if ssr_on { "on" } else { "off" };
        WidgetInfo::labeled(Role::Image, true, format!("Boiler cross-section, heater {heater}"))
    });
    let scale = (rect.width() / VIEW.x).min(rect.height() / VIEW.y);
    let canvas = Canvas { painter: &ui.painter_at(rect), origin: rect.center() - VIEW * scale / 2.0, scale };
    let time = sim.elapsed_s() as f32;

    draw_boiler(&canvas, plant.boiler_c as f32, time);
    draw_coil(&canvas, plant.coil_c as f32, ssr_on);
    draw_probe(&canvas);
    draw_group_head(&canvas, plant.shot, time);
    if plant.shot {
        canvas.line(&[(12.0, 118.0), (40.0, 118.0)], canvas.stroke(3.0, ICE));
        let arrow = [(48.0, 118.0), (38.0, 112.5), (38.0, 123.5)].map(|(x, y)| canvas.at(x, y));
        canvas.painter.add(Shape::convex_polygon(arrow.to_vec(), ICE, Stroke::NONE));
        canvas.text(12.0, 108.0, Align2::LEFT_CENTER, "COLD", 9.0, ICE);
    }
    if plant.overheat_fault {
        let shell = canvas.rect(44.0, 26.0, 124.0, 146.0);
        canvas.painter.rect_stroke(shell, 22.0 * scale, canvas.stroke(2.0, tint(BRICK, 0.8)), StrokeKind::Outside);
    }
}

// Mixing COLD and HOT directly turns muddy gray halfway.
fn water_color(boiler_c: f32) -> Color32 {
    const COLD: Color32 = Color32::from_rgb(0x5a, 0x8f, 0x96);
    const LATTE: Color32 = Color32::from_rgb(0xb0, 0x7a, 0x4c);
    const HOT: Color32 = Color32::from_rgb(0xd0, 0x62, 0x22);
    let warmth = (boiler_c - COLD_C) / 115.0;
    if warmth < 0.4 { mix(COLD, LATTE, warmth / 0.4) } else { mix(LATTE, HOT, (warmth - 0.4) / 0.6) }
}

fn draw_boiler(canvas: &Canvas, boiler_c: f32, time: f32) {
    let shell = canvas.rect(46.0, 28.0, 120.0, 142.0);
    let radius = 20.0 * canvas.scale;
    canvas.painter.rect_filled(shell, radius, WELL);

    let water = water_color(boiler_c);
    let bottom = eframe::egui::CornerRadius { nw: 0, ne: 0, sw: 16, se: 16 } * canvas.scale;
    canvas.painter.rect_filled(canvas.rect(50.0, 72.0, 112.0, 94.0), bottom, tint(water, 0.55));
    let surface: Vec<(f32, f32)> = (0..=28)
        .map(|step| {
            let x = 50.0 + step as f32 * 4.0;
            (x, 72.0 + (x * 0.16 + time * 2.0).sin() * 0.9)
        })
        .collect();
    canvas.line(&surface, canvas.stroke(1.5, water));

    let steam = ((boiler_c - 100.0) / 30.0).clamp(0.0, 1.0);
    if steam > 0.0 {
        for index in 0..5 {
            let rise = (time * 0.5 + index as f32 * 0.2).fract();
            let x = 66.0 + index as f32 * 20.0 + (time * 2.0 + index as f32).sin() * 2.0;
            let fade = steam * (1.0 - rise) * 0.7;
            canvas.painter.circle_filled(
                canvas.at(x, 68.0 - rise * 28.0),
                (2.0 + rise * 3.0) * canvas.scale,
                tint(TEXT, fade),
            );
        }
    }
    canvas.painter.rect_stroke(shell, radius, canvas.stroke(3.5, COPPER), StrokeKind::Middle);
    canvas.painter.text(
        canvas.at(106.0, 96.0),
        Align2::CENTER_CENTER,
        format!("{boiler_c:.1}°C"),
        mono_bold_font(18.0 * canvas.scale),
        CREAM,
    );
}

fn draw_coil(canvas: &Canvas, coil_c: f32, ssr_on: bool) {
    let heat = (coil_c - COLD_C) / 150.0;
    let color = mix(MUTED, BRICK, heat);
    let coil: Vec<(f32, f32)> = (0..=72)
        .map(|step| {
            let x = 62.0 + step as f32 * 88.0 / 72.0;
            (x, 142.0 + (step as f32 * std::f32::consts::TAU / 12.0).sin() * 8.0)
        })
        .collect();
    if ssr_on {
        canvas.line(&coil, canvas.stroke(10.0, tint(CARAMEL, 0.25)));
    }
    canvas.line(&coil, canvas.stroke(3.5, if ssr_on { mix(color, CARAMEL, 0.5) } else { color }));
    let leads = canvas.stroke(2.0, MOCHA);
    canvas.line(&[(62.0, 142.0), (56.0, 142.0), (56.0, 182.0)], leads);
    canvas.line(&[(150.0, 142.0), (156.0, 142.0), (156.0, 182.0)], leads);
    let (label, color) = if ssr_on { ("SSR ON", CARAMEL) } else { ("SSR OFF", MUTED) };
    canvas.text(106.0, 184.0, Align2::CENTER_CENTER, label, 10.0, color);
}

fn draw_probe(canvas: &Canvas) {
    canvas.line(&[(66.0, 16.0), (66.0, 84.0)], canvas.stroke(2.0, MUTED));
    canvas.painter.circle_filled(canvas.at(66.0, 84.0), 3.5 * canvas.scale, SAGE);
    canvas.text(72.0, 14.0, Align2::LEFT_CENTER, "NTC", 9.0, MUTED);
}

fn draw_group_head(canvas: &Canvas, pouring: bool, time: f32) {
    let pipe = canvas.stroke(5.0, COPPER);
    canvas.line(&[(168.0, 84.0), (196.0, 84.0), (196.0, 104.0)], pipe);
    canvas.painter.rect_filled(canvas.rect(184.0, 104.0, 24.0, 8.0), 2.0 * canvas.scale, MUTED);
    let cup = [(185.0, 150.0), (207.0, 150.0), (203.5, 168.0), (188.5, 168.0)].map(|(x, y)| canvas.at(x, y));
    canvas.painter.add(Shape::closed_line(cup.to_vec(), canvas.stroke(2.0, MUTED)));
    if pouring {
        canvas.line(&[(196.0, 113.0), (196.0, 165.0)], canvas.stroke(2.5, COFFEE));
        for index in 0..3 {
            let fall = (time * 1.6 + index as f32 / 3.0).fract();
            canvas.painter.circle_filled(canvas.at(196.0, 114.0 + fall * 48.0), 2.2 * canvas.scale, CARAMEL);
        }
    }
}
