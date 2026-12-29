use crate::app::Stage;
use crate::style::{self, CERAMIC, INK, INK_SOFT, LATTE_LINE};
use iced::alignment::Vertical;
use iced::mouse::Cursor;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke, gradient};
use iced::widget::text;
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, Vector, color};

// Drawn at this size, then scaled to fit the window
const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 372.0;
const CENTER: f32 = 160.0;

const DRIPPER_TOP: f32 = 78.0;
const DRIPPER_TIP: f32 = 182.0;
const SERVER_TOP: f32 = 194.0;
const SERVER_BOTTOM: f32 = 346.0;
const SERVER_CORNER: f32 = 14.0;
// Surface level once all the water has been poured
const FULL_LEVEL: f32 = 232.0;

pub struct Scene {
    pub grams: f32,
    pub targets: Vec<f32>,
    pub poured_ml: f32,
    pub secs: f32,
    pub stage: Stage,
    pub is_running: bool,
}

fn server_radius(y: f32) -> f32 {
    let shoulder = ((y - SERVER_TOP) / 74.0).clamp(0.0, 1.0);
    let smooth = shoulder * shoulder * (3.0 - 2.0 * shoulder);
    let below = (y - (SERVER_BOTTOM - SERVER_CORNER)).max(0.0);
    let inset = SERVER_CORNER - (SERVER_CORNER.powi(2) - below.powi(2)).max(0.0).sqrt();
    40.0 + 38.0 * smooth - inset
}

fn dripper_radius(y: f32) -> f32 {
    let t = (y - DRIPPER_TOP) / (DRIPPER_TIP - DRIPPER_TOP);
    80.0 - 62.0 * t
}

/// Outline of a symmetric vessel, cut from `top` to `bottom`
fn slice(radius: fn(f32) -> f32, top: f32, bottom: f32) -> Path {
    let steps = 40;
    let y = |i: i32| top + (bottom - top) * i as f32 / steps as f32;
    Path::new(|p| {
        p.move_to(Point::new(CENTER - radius(top), top));
        for i in 0..=steps {
            p.line_to(Point::new(CENTER + radius(y(i)), y(i)));
        }
        for i in (0..=steps).rev() {
            p.line_to(Point::new(CENTER - radius(y(i)), y(i)));
        }
        p.close();
    })
}

fn line(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
}

fn slab(x: f32, y: f32, width: f32, height: f32) -> Path {
    Path::new(|p| {
        p.rounded_rectangle(
            Point::new(x, y),
            Size::new(width, height),
            (height / 2.0).into(),
        );
    })
}

impl Scene {
    fn level_y(&self, ml: f32) -> f32 {
        let total = self.targets.last().copied().unwrap_or(1.0);
        SERVER_BOTTOM - (SERVER_BOTTOM - FULL_LEVEL) * ml / total
    }

    fn bed_top(&self) -> f32 {
        DRIPPER_TIP - 26.0 - self.grams * 0.8
    }

    fn server(&self, frame: &mut Frame) {
        let glass = slice(server_radius, SERVER_TOP, SERVER_BOTTOM);

        frame.stroke(
            &Path::new(|p| {
                p.move_to(Point::new(CENTER + 70.0, 238.0));
                p.bezier_curve_to(
                    Point::new(CENTER + 128.0, 222.0),
                    Point::new(CENTER + 126.0, 318.0),
                    Point::new(CENTER + 84.0, 316.0),
                );
            }),
            line(INK, 9.0),
        );
        frame.fill(&glass, Color { a: 0.55, ..CERAMIC });

        if self.poured_ml > 0.0 {
            let top = self.level_y(self.poured_ml);
            let coffee = gradient::Linear::new(
                Point::new(CENTER, FULL_LEVEL),
                Point::new(CENTER, SERVER_BOTTOM),
            )
            .add_stop(0.0, color!(0x7A3B1A))
            .add_stop(1.0, color!(0x2C130A));
            frame.fill(
                &slice(server_radius, top, SERVER_BOTTOM),
                canvas::Fill::from(canvas::Gradient::from(coffee)),
            );
            let r = server_radius(top) - 3.0;
            if r > 0.0 {
                frame.stroke(
                    &Path::line(Point::new(CENTER - r, top), Point::new(CENTER + r, top)),
                    line(style::CREMA, 2.5),
                );
            }
        }
        frame.stroke(&glass, line(LATTE_LINE, 2.0));
        frame.fill(&slab(CENTER - 46.0, SERVER_TOP - 5.0, 92.0, 10.0), INK);

        self.marks(frame);
    }

    fn marks(&self, frame: &mut Frame) {
        // Labels overlap when targets are close, so place the current step first, then the total
        let mut order: Vec<usize> = (0..self.targets.len()).rev().collect();
        order.sort_by_key(|&i| self.stage != Stage::Pour(i));
        let mut labels: Vec<f32> = Vec::new();

        for i in order {
            let target = self.targets[i];
            let y = self.level_y(target);
            let edge = CENTER - server_radius(y);
            let current = self.stage == Stage::Pour(i);
            let (ink, width) = if current { (INK, 3.0) } else { (INK_SOFT, 1.5) };
            frame.stroke(
                &Path::line(Point::new(edge - 10.0, y), Point::new(edge, y)),
                line(ink, width),
            );
            if labels.iter().any(|label| (label - y).abs() < 16.0) {
                continue;
            }
            labels.push(y);
            frame.fill_text(canvas::Text {
                content: format!("{target:.0} ml"),
                position: Point::new(edge - 16.0, y),
                color: ink,
                size: if current { 17.0 } else { 14.0 }.into(),
                font: style::DIGITS,
                align_x: text::Alignment::Right,
                align_y: Vertical::Center,
                ..canvas::Text::default()
            });
        }
    }

    fn dripper(&self, frame: &mut Frame) {
        // Paper filter
        frame.fill(
            &Path::new(|p| {
                p.move_to(Point::new(CENTER - 84.0, DRIPPER_TOP - 14.0));
                p.line_to(Point::new(CENTER + 84.0, DRIPPER_TOP - 14.0));
                p.line_to(Point::new(CENTER + 72.0, DRIPPER_TOP + 8.0));
                p.line_to(Point::new(CENTER - 72.0, DRIPPER_TOP + 8.0));
                p.close();
            }),
            color!(0xF3E9DA),
        );
        frame.stroke(
            &Path::new(|p| {
                p.move_to(Point::new(CENTER + 72.0, DRIPPER_TOP + 12.0));
                p.bezier_curve_to(
                    Point::new(CENTER + 124.0, DRIPPER_TOP + 8.0),
                    Point::new(CENTER + 112.0, DRIPPER_TOP + 72.0),
                    Point::new(CENTER + 46.0, DRIPPER_TOP + 60.0),
                );
            }),
            line(CERAMIC, 9.0),
        );
        frame.fill(&slice(dripper_radius, DRIPPER_TOP, DRIPPER_TIP), CERAMIC);

        let inner = |y: f32| dripper_radius(y) - 7.0;
        let bed_top = self.bed_top();
        if matches!(self.stage, Stage::Pour(_)) {
            let is_bloom = self.stage == Stage::Pour(0);
            let water_top = bed_top - if is_bloom { 7.0 } else { 18.0 };
            if self.is_running {
                self.kettle(frame, water_top);
            }
            frame.fill(&slice(inner, water_top, bed_top + 1.0), color!(0xA8683A));
            if is_bloom {
                for i in 0..7 {
                    let x = CENTER - 33.0 + 11.0 * i as f32;
                    let swell = (self.secs * 1.6 + i as f32 * 1.9).sin() * 0.5 + 0.5;
                    frame.fill(
                        &Path::circle(Point::new(x, water_top), 2.5 + 3.0 * swell),
                        color!(0xC98F5B),
                    );
                }
            }
        }
        frame.fill(&slice(inner, bed_top, DRIPPER_TIP - 6.0), color!(0x4B2816));

        let rim = slab(CENTER - 88.0, DRIPPER_TOP - 5.0, 176.0, 10.0);
        let foot = slab(CENTER - 58.0, DRIPPER_TIP - 3.0, 116.0, 9.0);
        for part in [rim, foot] {
            frame.fill(&part, CERAMIC);
            frame.stroke(&part, line(LATTE_LINE, 1.0));
        }
    }

    fn kettle(&self, frame: &mut Frame, water_top: f32) {
        let x = CENTER + (self.secs * 1.5).sin() * 22.0;
        frame.stroke(
            &Path::line(Point::new(x, 26.0), Point::new(x, water_top)),
            line(color!(0x8FB4BD), 3.5),
        );
        frame.stroke(
            &Path::new(|p| {
                p.move_to(Point::new(x, 24.0));
                p.bezier_curve_to(
                    Point::new(x + 6.0, 0.0),
                    Point::new(x + 44.0, 34.0),
                    Point::new(x + 86.0, 6.0),
                );
            }),
            line(INK, 8.0),
        );
    }

    fn drops(&self, frame: &mut Frame) {
        let floor = self.level_y(self.poured_ml);
        for i in 0..3 {
            let fall = (self.secs * 1.4 + i as f32 / 3.0).fract();
            let y = SERVER_TOP + 8.0 + (floor - SERVER_TOP - 10.0) * fall * fall;
            frame.fill(&Path::circle(Point::new(CENTER, y), 2.6), color!(0x5A2A14));
        }
    }

    fn steam(&self, frame: &mut Frame) {
        for (dx, height) in [(-20.0, 58.0), (0.0, 84.0), (20.0, 58.0)] {
            let (x, bottom) = (CENTER + dx, SERVER_TOP - 18.0);
            frame.stroke(
                &Path::new(|p| {
                    p.move_to(Point::new(x, bottom));
                    p.bezier_curve_to(
                        Point::new(x - 16.0, bottom - height * 0.35),
                        Point::new(x + 16.0, bottom - height * 0.65),
                        Point::new(x, bottom - height),
                    );
                }),
                line(CERAMIC, 5.0),
            );
        }
    }
}

impl<Message> canvas::Program<Message> for Scene {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let scale = (bounds.width / WIDTH).min(bounds.height / HEIGHT);
        frame.translate(Vector::new(
            (bounds.width - WIDTH * scale) / 2.0,
            (bounds.height - HEIGHT * scale) / 2.0,
        ));
        frame.scale(scale);

        // Weighing scale under the server
        frame.fill(&slab(CENTER - 104.0, SERVER_BOTTOM + 3.0, 208.0, 16.0), INK);

        self.server(&mut frame);
        if self.stage == Stage::Done {
            self.steam(&mut frame);
        } else {
            if self.is_running {
                self.drops(&mut frame);
            }
            self.dripper(&mut frame);
        }
        vec![frame.into_geometry()]
    }
}
