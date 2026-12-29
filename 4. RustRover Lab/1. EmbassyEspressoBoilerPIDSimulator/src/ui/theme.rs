use std::sync::Arc;

use eframe::egui::{
    self, Align, Button, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, IntoAtoms, Label, Layout,
    Mesh, Painter, Pos2, Rect, Response, RichText, Role, Sense, Shadow, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

const ROAST_TOP: Color32 = Color32::from_rgb(0x2b, 0x1c, 0x14);
const ROAST_BOTTOM: Color32 = Color32::from_rgb(0x12, 0x0b, 0x08);
pub const WELL: Color32 = Color32::from_rgb(0x1a, 0x11, 0x0d);
pub const CARD: Color32 = Color32::from_rgb(0x2a, 0x1d, 0x16);
pub const EDGE: Color32 = Color32::from_rgb(0x43, 0x30, 0x25);
pub const COCOA: Color32 = Color32::from_rgb(0x3a, 0x2a, 0x21);
pub const MOCHA: Color32 = Color32::from_rgb(0x66, 0x4c, 0x3c);
pub const COPPER: Color32 = Color32::from_rgb(0xb8, 0x7d, 0x4b);
pub const CREAM: Color32 = Color32::from_rgb(0xfb, 0xf3, 0xe7);
pub const TEXT: Color32 = Color32::from_rgb(0xea, 0xdc, 0xcb);
pub const MUTED: Color32 = Color32::from_rgb(0xb9, 0xa3, 0x8f);
pub const CARAMEL: Color32 = Color32::from_rgb(0xe5, 0xa2, 0x4a);
pub const ESPRESSO: Color32 = Color32::from_rgb(0x23, 0x16, 0x0f);
// Chart and status only. Checked as a set with CARAMEL for color blindness; don't change one alone.
pub const TEAL: Color32 = Color32::from_rgb(0x5f, 0xb8, 0xbc);
pub const SAGE: Color32 = Color32::from_rgb(0x9d, 0xbe, 0x72);
pub const BRICK: Color32 = Color32::from_rgb(0xe8, 0x67, 0x4f);
pub const ICE: Color32 = Color32::from_rgb(0x9a, 0xd0, 0xe6);

const PANEL_PADDING: f32 = 16.0;

fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

fn mono_bold_family() -> FontFamily {
    FontFamily::Name("mono-bold".into())
}

pub fn mono_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn mono_bold_font(size: f32) -> FontId {
    FontId::new(size, mono_bold_family())
}

pub fn sans(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).size(size).color(color)
}

pub fn semibold(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(FontId::new(size, semibold_family())).color(color)
}

pub fn mono(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(mono_font(size)).color(color)
}

pub fn mono_bold(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(mono_bold_font(size)).color(color)
}

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::empty();
    for (name, family, bytes) in [
        ("Inter", FontFamily::Proportional, &include_bytes!("../../assets/fonts/Inter-Regular.otf")[..]),
        ("Inter SemiBold", semibold_family(), &include_bytes!("../../assets/fonts/Inter-SemiBold.otf")[..]),
        ("JetBrains Mono", FontFamily::Monospace, &include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf")[..]),
        ("JetBrains Mono Bold", mono_bold_family(), &include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        fonts.families.insert(family, vec![name.into()]);
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals.panel_fill = ROAST_BOTTOM;
        style.visuals.selection.bg_fill = tint(CARAMEL, 0.35);
        style.visuals.selection.stroke = Stroke::new(1.0, CREAM);
        style.visuals.widgets.noninteractive.fg_stroke.color = TEXT;
        style.visuals.widgets.open.fg_stroke.color = CREAM;
        style.visuals.override_text_color = None;
        style.visuals.extreme_bg_color = WELL;
        style.visuals.widgets.open.weak_bg_fill = CARD;
        style.interaction.selectable_labels = false;
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(12.0, 6.0);
    });
}

pub fn tint(color: Color32, alpha: f32) -> Color32 {
    color.gamma_multiply(alpha)
}

pub fn mix(from: Color32, to: Color32, t: f32) -> Color32 {
    from.lerp_to_gamma(to, t.clamp(0.0, 1.0))
}

pub fn paint_background(painter: &Painter, rect: Rect) {
    let mut roast = Mesh::default();
    roast.colored_vertex(rect.left_top(), ROAST_TOP);
    roast.colored_vertex(rect.right_top(), ROAST_TOP);
    roast.colored_vertex(rect.left_bottom(), ROAST_BOTTOM);
    roast.colored_vertex(rect.right_bottom(), ROAST_BOTTOM);
    roast.add_triangle(0, 1, 2);
    roast.add_triangle(1, 2, 3);
    painter.add(roast);

    const SPOKES: u32 = 48;
    let center = rect.left_top() + vec2(rect.width() * 0.3, 0.0);
    let radius = vec2(rect.width() * 0.55, rect.height() * 0.6);
    let mut glow = Mesh::default();
    glow.colored_vertex(center, tint(CARAMEL, 0.10));
    for spoke in 0..=SPOKES {
        let (sin, cos) = (spoke as f32 / SPOKES as f32 * std::f32::consts::TAU).sin_cos();
        glow.colored_vertex(center + radius * vec2(cos, sin), Color32::TRANSPARENT);
        if spoke > 0 {
            glow.add_triangle(0, spoke, spoke + 1);
        }
    }
    painter.with_clip_rect(rect).add(glow);
}

pub fn panel(ui: &mut Ui, name: &str, rect: Rect, add: impl FnOnce(&mut Ui)) {
    let shadow = Shadow { offset: [0, 8], blur: 26, spread: 0, color: Color32::from_black_alpha(80) };
    ui.painter().add(shadow.as_shape(rect, 14.0));
    ui.painter().rect(rect, 14.0, CARD, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    ui.painter().hline(rect.x_range().shrink(14.0), rect.top() + 1.5, Stroke::new(1.0, tint(CREAM, 0.07)));
    let inner = rect.shrink(PANEL_PADDING);
    let mut child = ui.new_child(UiBuilder::new().id_salt(name).max_rect(inner));
    add(&mut child);
    #[cfg(test)]
    {
        let used = child.min_rect();
        assert!(
            used.bottom() <= inner.bottom() + 1.0 && used.right() <= inner.right() + 1.0,
            "{name} card overflows: used {used:?}, available {inner:?}"
        );
    }
}

pub fn window_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, MOCHA))
        .corner_radius(14.0)
        .inner_margin(16.0)
        .shadow(Shadow { offset: [0, 16], blur: 48, spread: 4, color: Color32::from_black_alpha(140) })
}

pub fn well(stroke: Color32) -> egui::Frame {
    egui::Frame::new().fill(WELL).stroke(Stroke::new(1.0, stroke)).corner_radius(8.0)
}

pub fn badge(ui: &mut Ui, text: &str, size: f32, color: Color32) -> Response {
    let (fill, stroke) = if color == MUTED { (COCOA, MOCHA) } else { (tint(color, 0.2), tint(color, 0.4)) };
    let galley = ui.painter().layout_no_wrap(text.into(), mono_bold_font(size), color);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(14.0, 6.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().rect(rect, 4.0, fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// Leaves the parent's layout cursor alone.
pub fn label_at(ui: &mut Ui, rect: Rect, layout: Layout, text: RichText) {
    ui.new_child(UiBuilder::new().max_rect(rect).layout(layout)).add(Label::new(text).extend());
}

#[derive(Clone, Copy)]
pub enum Tone {
    Primary,
    Neutral,
    Accent(Color32),
}

impl Tone {
    fn apply(self, ui: &mut Ui) {
        let primary = [CARAMEL, mix(CARAMEL, CREAM, 0.2), mix(CARAMEL, ESPRESSO, 0.15)];
        let widgets = &mut ui.visuals_mut().widgets;
        for (step, state) in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active].into_iter().enumerate()
        {
            let press = step as f32 / 2.0;
            let (fill, edge) = match self {
                Tone::Primary => (primary[step], mix(primary[step], CREAM, 0.25)),
                Tone::Neutral => (mix(COCOA, MOCHA, press), MOCHA),
                Tone::Accent(color) => (tint(color, 0.15 + 0.2 * press), tint(color, 0.4 + 0.4 * press)),
            };
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, edge);
            state.corner_radius = 8.0.into();
            state.expansion = 0.0;
        }
    }
}

pub fn button<'a>(ui: &mut Ui, content: impl IntoAtoms<'a>, tone: Tone) -> Response {
    ui.scope(|ui| {
        tone.apply(ui);
        ui.add(Button::new(content).min_size(vec2(0.0, 30.0)))
    })
    .inner
}

pub fn full_width_button(ui: &mut Ui, text: RichText, tone: Tone, enabled: bool, height: f32) -> Response {
    let size = vec2(ui.available_width(), height);
    ui.add_enabled_ui(enabled, |ui| {
        tone.apply(ui);
        ui.add_sized(size, Button::new(text))
    })
    .inner
}

pub fn slider_style(ui: &mut Ui, rail_height: f32) {
    ui.spacing_mut().slider_rail_height = rail_height;
    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = tint(CARAMEL, 0.75);
    visuals.widgets.inactive.bg_fill = MOCHA;
    for state in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active] {
        state.fg_stroke = Stroke::new(2.0, CARAMEL);
    }
}

pub fn at_right<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) {
    ui.with_layout(Layout::right_to_left(Align::Center), add);
}

pub fn text_button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let response = ui.add(Button::new(mono(text, 11.0, color)).frame(false));
    if response.hovered() || response.has_focus() {
        let y = response.rect.bottom() - 4.0;
        let x = response.rect.x_range().shrink(ui.spacing().button_padding.x.min(response.rect.width() / 4.0));
        ui.painter().hline(x, y, Stroke::new(1.0, color));
    }
    response
}

pub fn wide_button(
    ui: &mut Ui,
    name: &str,
    height: f32,
    color: Color32,
    lit: bool,
    add: impl FnOnce(&mut Ui),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let strength = if response.is_pointer_button_down_on() {
        0.25
    } else if response.hovered() {
        0.2
    } else {
        0.1
    };
    let fill = if lit { tint(color, strength) } else { mix(WELL, tint(color, 0.2), strength * 2.0) };
    let edge = if response.has_focus() {
        color
    } else if lit || response.hovered() {
        tint(color, 0.45)
    } else {
        EDGE
    };
    ui.painter().rect(rect, 12.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    let layout = Layout::left_to_right(Align::Center);
    let mut child = ui.new_child(UiBuilder::new().id_salt(name).max_rect(rect.shrink2(vec2(14.0, 8.0))).layout(layout));
    add(&mut child);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A cup under a heating element, in a 24×24 grid.
const ICON: [&[(f32, f32)]; 3] = [
    &[(3.5, 6.0), (6.0, 6.0), (7.5, 3.0), (9.5, 9.0), (11.5, 3.0), (13.5, 9.0), (15.0, 6.0), (17.5, 6.0)],
    &[(4.0, 12.0), (17.0, 12.0), (16.0, 18.0), (13.5, 21.0), (7.5, 21.0), (5.0, 18.0), (4.0, 12.0), (17.0, 12.0)],
    &[(17.0, 13.0), (20.5, 13.0), (20.5, 16.5), (16.2, 17.0)],
];

pub fn icon_shapes(rect: Rect, stroke: Stroke) -> impl Iterator<Item = Shape> {
    let scale = rect.width() / 24.0;
    ICON.iter().map(move |line| Shape::line(line.iter().map(|&(x, y)| rect.min + vec2(x, y) * scale).collect(), stroke))
}

pub fn window_icon() -> egui::IconData {
    const SIZE: usize = 64;
    const INSET: f32 = 7.0;
    const HALF_WIDTH: f32 = 2.4;
    let scale = (SIZE as f32 - INSET * 2.0) / 24.0;
    let place = |(x, y): (f32, f32)| pos2(x, y) * scale + vec2(INSET, INSET);
    let segments: Vec<[Pos2; 2]> =
        ICON.iter().flat_map(|line| line.windows(2).map(|ends| [place(ends[0]), place(ends[1])])).collect();
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for index in 0..SIZE * SIZE {
        let pixel = pos2((index % SIZE) as f32 + 0.5, (index / SIZE) as f32 + 0.5);
        let distance = segments.iter().map(|ends| distance_to_segment(pixel, *ends)).fold(f32::MAX, f32::min);
        let color = mix(ROAST_TOP, CARAMEL, HALF_WIDTH + 0.5 - distance);
        let corner = ((pixel - pos2(32.0, 32.0)).abs() - vec2(18.0, 18.0)).max(Vec2::ZERO).length();
        let alpha = (14.5 - corner).clamp(0.0, 1.0) * 255.0;
        rgba.extend([color.r(), color.g(), color.b(), alpha as u8]);
    }
    egui::IconData { rgba, width: SIZE as u32, height: SIZE as u32 }
}

fn distance_to_segment(point: Pos2, [start, end]: [Pos2; 2]) -> f32 {
    let along = end - start;
    let t = ((point - start).dot(along) / along.length_sq()).clamp(0.0, 1.0);
    point.distance(start + along * t)
}
