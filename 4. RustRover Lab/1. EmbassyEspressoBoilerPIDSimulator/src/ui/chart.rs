use boiler_firmware::SAFETY_CUTOFF_C;
use eframe::egui::{
    Align2, Color32, Mesh, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::theme::{BRICK, CARAMEL, CARD, EDGE, MOCHA, MUTED, SAGE, TEAL, TEXT, WELL, mono_bold_font, mono_font, tint};
use crate::sim::{HISTORY_S, Sample, Simulator};

const TEMP_MAX_C: f32 = 175.0;
const TEMP_STEP_C: f32 = 25.0;
const TIME_STEP_S: f64 = 30.0;

struct Plot {
    temp: Rect,
    duty: Rect,
    start_s: f64,
}

impl Plot {
    fn x(&self, t_s: f64) -> f32 {
        self.temp.left() + ((t_s - self.start_s) / HISTORY_S) as f32 * self.temp.width()
    }

    fn temp_y(&self, celsius: f32) -> f32 {
        self.temp.bottom() - celsius / TEMP_MAX_C * self.temp.height()
    }

    fn duty_y(&self, duty: f32) -> f32 {
        self.duty.bottom() - duty * self.duty.height()
    }
}

pub fn clock_text(t_s: f64) -> String {
    let tenths = (t_s * 10.0) as u64;
    format!("{:02}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

pub fn show(ui: &mut Ui, sim: &Simulator, height: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    response.widget_info(|| {
        let status = sim.status();
        WidgetInfo::labeled(
            Role::Image,
            true,
            format!(
                "Telemetry chart: boiler {:.1}°C, target {:.1}°C, duty {:.0}%",
                sim.plant().boiler_c,
                status.target_c,
                status.duty * 100.0
            ),
        )
    });
    let painter = ui.painter_at(rect);
    painter.rect(rect, 8.0, WELL, Stroke::new(1.0, EDGE), StrokeKind::Inside);

    let area = Rect::from_min_max(rect.min + vec2(44.0, 14.0), rect.max - vec2(14.0, 24.0));
    let duty_height = (area.height() * 0.2).max(36.0);
    let plot = Plot {
        temp: Rect::from_min_max(area.min, pos2(area.right(), area.bottom() - duty_height - 16.0)),
        duty: Rect::from_min_max(pos2(area.left(), area.bottom() - duty_height), area.max),
        start_s: (sim.elapsed_s() - HISTORY_S).max(0.0),
    };
    draw_axes(&painter, &plot);
    draw_series(&painter, &plot, sim);
    if let Some(pointer) = response.hover_pos().filter(|pointer| area.contains(*pointer)) {
        draw_readout(&painter, &plot, sim, pointer);
    }
}

fn draw_axes(painter: &Painter, plot: &Plot) {
    let grid = Stroke::new(1.0, EDGE);
    let label = |pos: Pos2, align: Align2, text: String| {
        painter.text(pos, align, text, mono_font(10.0), MUTED);
    };
    let x = plot.temp.x_range();
    for step in 0..=(TEMP_MAX_C / TEMP_STEP_C) as usize {
        let celsius = step as f32 * TEMP_STEP_C;
        let y = plot.temp_y(celsius);
        painter.hline(x, y, grid);
        label(pos2(x.min - 6.0, y), Align2::RIGHT_CENTER, format!("{celsius:.0}°"));
    }
    for (duty, text) in [(0.0, "0%"), (1.0, "100%")] {
        let y = plot.duty_y(duty);
        painter.hline(x, y, grid);
        label(pos2(x.min - 6.0, y), Align2::RIGHT_CENTER, text.into());
    }
    let mut tick = (plot.start_s / TIME_STEP_S).ceil() * TIME_STEP_S;
    while tick <= plot.start_s + HISTORY_S {
        let at = plot.x(tick);
        for band in [plot.temp, plot.duty] {
            painter.vline(at, band.y_range(), Stroke::new(1.0, tint(EDGE, 0.6)));
        }
        let align = if at > x.max - 16.0 { Align2::RIGHT_TOP } else { Align2::CENTER_TOP };
        let whole = tick as u64;
        label(pos2(at, plot.duty.bottom() + 5.0), align, format!("{:02}:{:02}", whole / 60, whole % 60));
        tick += TIME_STEP_S;
    }
}

fn draw_series(painter: &Painter, plot: &Plot, sim: &Simulator) {
    let cutoff_y = plot.temp_y(SAFETY_CUTOFF_C);
    let cutoff = [pos2(plot.temp.left(), cutoff_y), pos2(plot.temp.right(), cutoff_y)];
    painter.extend(Shape::dashed_line(&cutoff, Stroke::new(1.5, tint(BRICK, 0.8)), 6.0, 4.0));

    let history = sim.history();
    let mut fill = Mesh::default();
    let mut duty_line = Vec::with_capacity(history.len());
    let mut target_line: Vec<Pos2> = Vec::new();
    let mut temp_line = Vec::with_capacity(history.len());
    for (index, sample) in history.iter().enumerate() {
        let x = plot.x(sample.t_s);
        let top = pos2(x, plot.duty_y(sample.duty));
        duty_line.push(top);
        fill.colored_vertex(top, tint(SAGE, 0.35));
        fill.colored_vertex(pos2(x, plot.duty.bottom()), tint(SAGE, 0.12));
        if index > 0 {
            let corner = index as u32 * 2;
            fill.add_triangle(corner - 2, corner - 1, corner);
            fill.add_triangle(corner - 1, corner, corner + 1);
        }
        // Dense points smear the dash pattern, so keep only the corners.
        let target = pos2(x, plot.temp_y(sample.target_c));
        match target_line.as_mut_slice() {
            [.., before, last] if before.y == target.y && last.y == target.y => *last = target,
            _ => target_line.push(target),
        }
        temp_line.push(pos2(x, plot.temp_y(sample.boiler_c)));
    }
    let head = temp_line.last().copied();
    painter.add(fill);
    painter.add(Shape::line(duty_line, Stroke::new(1.5, tint(SAGE, 0.8))));
    painter.extend(Shape::dashed_line(&target_line, Stroke::new(1.5, TEAL), 6.0, 4.0));
    painter.add(Shape::line(temp_line, Stroke::new(2.0, CARAMEL)));
    if let Some(head) = head {
        painter.circle(head, 4.5, CARAMEL, Stroke::new(2.0, WELL));
    }
}

fn draw_readout(painter: &Painter, plot: &Plot, sim: &Simulator, pointer: Pos2) {
    let distance = |sample: &Sample| (plot.x(sample.t_s) - pointer.x).abs();
    let Some(sample) = sim.history().iter().min_by(|a, b| distance(a).total_cmp(&distance(b))) else {
        return;
    };
    let x = plot.x(sample.t_s);
    painter.vline(x, plot.temp.top()..=plot.duty.bottom(), Stroke::new(1.0, MUTED));
    painter.circle(pos2(x, plot.temp_y(sample.boiler_c)), 4.0, CARAMEL, Stroke::new(2.0, WELL));
    painter.circle(pos2(x, plot.duty_y(sample.duty)), 4.0, SAGE, Stroke::new(2.0, WELL));

    let rows: [(Color32, String, &str); 3] = [
        (CARAMEL, format!("{:.1}°C", sample.boiler_c), "Boiler"),
        (TEAL, format!("{:.1}°C", sample.target_c), "Target"),
        (SAGE, format!("{:.1}%", sample.duty * 100.0), "SSR duty"),
    ];
    let size = vec2(156.0, 82.0);
    let left = if x + 12.0 + size.x < plot.temp.right() { x + 12.0 } else { x - 12.0 - size.x };
    let card = Rect::from_min_size(pos2(left, plot.temp.top() + 6.0), size);
    painter.rect(card, 6.0, CARD, Stroke::new(1.0, MOCHA), StrokeKind::Inside);
    let origin = card.min + vec2(10.0, 8.0);
    painter.text(origin, Align2::LEFT_TOP, format!("T+{}", clock_text(sample.t_s)), mono_font(10.5), MUTED);
    for (index, (color, value, name)) in rows.into_iter().enumerate() {
        let y = origin.y + 26.0 + index as f32 * 17.0;
        painter.hline(origin.x..=origin.x + 10.0, y, Stroke::new(2.0, color));
        painter.text(pos2(origin.x + 16.0, y), Align2::LEFT_CENTER, value, mono_bold_font(11.5), TEXT);
        painter.text(pos2(card.right() - 10.0, y), Align2::RIGHT_CENTER, name, mono_font(10.5), MUTED);
    }
}
