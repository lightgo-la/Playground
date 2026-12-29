use crate::app::{Advice, App, Message, Stage, Swap};
use crate::recipe::{GRAMS, RATIO, Step};
use crate::scene::Scene;
use crate::style::{self, BOLD, DIGITS};
use iced::widget::{
    Column, button, canvas, column, container, progress_bar, row, slider, space, text, text_input,
};
use iced::{Alignment, Element, Fill, FillPortion, Font};

pub const REQUEST_ID: &str = "request";
pub const AI_NOTICE: &str = "AI can be wrong. Check the recipe first.";

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        let steps = self.recipe.steps();
        row![
            container(self.recipe_panel(&steps))
                .style(style::latte)
                .padding([28, 32])
                .width(FillPortion(6))
                .height(Fill),
            container(self.brew_panel(&steps))
                .style(style::espresso)
                .padding([28, 44])
                .width(FillPortion(7))
                .height(Fill),
        ]
        .into()
    }

    fn recipe_panel(&self, steps: &[Step]) -> Element<'_, Message> {
        let secs = self.elapsed.as_secs_f32();
        let scene = Scene {
            grams: self.recipe.grams,
            targets: steps.iter().map(|step| step.target_ml).collect(),
            poured_ml: self.recipe.poured_ml(secs),
            secs,
            stage: self.stage(),
            is_running: self.is_running(),
        };

        column![
            text(crate::TITLE).size(20).font(BOLD),
            canvas(scene).width(Fill).height(Fill),
            row![
                setting(
                    "Coffee",
                    format!("{:.0} g", self.recipe.grams),
                    slider(GRAMS, self.recipe.grams, Message::GramsChanged).step(1.0_f32),
                ),
                setting(
                    "Ratio",
                    format!("1 : {:.1}", self.recipe.ratio),
                    slider(RATIO, self.recipe.ratio, Message::RatioChanged).step(0.5_f32),
                ),
            ]
            .spacing(28),
            row![
                fact(
                    "Water",
                    5,
                    format!("{:.0} ml", self.recipe.total_ml()),
                    DIGITS
                ),
                fact("Temp", 4, format!("{}°C", self.recipe.celsius), DIGITS),
                fact(
                    "Grind",
                    10,
                    self.recipe.grind.label().to_string(),
                    style::BODY
                ),
                self.default_button(),
            ]
            .align_y(Alignment::Center),
            self.request_box(),
        ]
        .spacing(14)
        .into()
    }

    fn default_button(&self) -> Element<'_, Message> {
        let swap = self.swap();
        let label = match swap {
            Some(Swap::Undo) => "Undo",
            _ => "Default",
        };
        button(text(label).size(13))
            .on_press_maybe(swap.map(|_| Message::SwapDefault))
            .padding([5, 10])
            .style(style::outline)
            .into()
    }

    fn request_box(&self) -> Element<'_, Message> {
        let can_ask = self.can_ask();
        let placeholder = match self.stage() {
            Stage::Done => "How did it taste?",
            _ => "e.g. bright, two cups",
        };
        let ready = can_ask && !self.request.trim().is_empty();

        let input = text_input(placeholder, &self.request)
            .id(REQUEST_ID)
            .on_input_maybe(can_ask.then_some(Message::RequestChanged))
            .on_submit(Message::Ask)
            .size(15)
            .padding([10, 14])
            .style(style::request_input);
        let send = button(text("Ask AI").size(15).font(BOLD))
            .on_press_maybe(ready.then_some(Message::Ask))
            .padding([10, 16])
            .style(style::ask);

        let advice = match &self.advice {
            Advice::None => None,
            Advice::Waiting => Some(text("Working out a recipe…").color(style::INK_SOFT)),
            Advice::Given(reason) => Some(text(format!("AI suggestion: {reason}"))),
            Advice::Failed(error) => Some(text(error).color(style::BERRY)),
        };

        column![row![input, send].spacing(8)]
            .push(advice.map(|advice| advice.size(14)))
            .push(text(AI_NOTICE).size(13).color(style::INK_SOFT))
            .spacing(8)
            .into()
    }

    fn brew_panel(&self, steps: &[Step]) -> Element<'_, Message> {
        let secs = self.elapsed.as_secs_f32();
        let (title, guide) = self.instructions(steps);

        let schedule = steps
            .iter()
            .enumerate()
            .map(|(i, step)| schedule_row(step, secs, self.stage() == Stage::Pour(i)));
        let schedule =
            Column::with_children(schedule).spacing(if steps.len() > 3 { 9 } else { 18 });

        column![
            text(title).size(30).font(BOLD).color(style::CREMA),
            text(guide).size(17),
            space::vertical(),
            big_clock(secs),
            text(self.up_next(steps)).size(18).color(style::FOAM_SOFT),
            space::vertical(),
            schedule,
            space::vertical(),
            self.controls(),
            self.footer(),
        ]
        .spacing(8)
        .into()
    }

    fn instructions(&self, steps: &[Step]) -> (String, String) {
        match self.stage() {
            Stage::Ready => (
                "Ready".to_string(),
                format!(
                    "Rinse the filter and level {:.0} g of coffee.",
                    self.recipe.grams
                ),
            ),
            Stage::Pour(i) => {
                let Step {
                    name, target_ml, ..
                } = &steps[i];
                let guide = if i == 0 {
                    format!("Wet all the grounds with {target_ml:.0} ml and wait.")
                } else {
                    format!("Pour in circles up to {target_ml:.0} ml.")
                };
                (name.clone(), guide)
            }
            Stage::Done => (
                "Done".to_string(),
                "Swirl the server gently, then serve.".to_string(),
            ),
        }
    }

    fn up_next(&self, steps: &[Step]) -> String {
        match self.stage() {
            Stage::Ready => {
                let total = self.recipe.duration().as_secs_f32();
                format!("Total brew time {}", clock(total))
            }
            Stage::Pour(_) if !self.is_running() => "Paused".to_string(),
            Stage::Pour(i) => {
                let next = steps.get(i + 1).map_or("Done", |step| &step.name);
                let left = steps[i].end - self.elapsed.as_secs_f32();
                format!("{next} in {}", clock(left.ceil()))
            }
            Stage::Done => "Enjoy your coffee".to_string(),
        }
    }

    fn controls(&self) -> Element<'_, Message> {
        let stage = self.stage();
        let action = match stage {
            Stage::Ready => "Start",
            Stage::Pour(_) if self.is_running() => "Pause",
            Stage::Pour(_) => "Resume",
            Stage::Done => "Brew another cup",
        };
        let can_reset = matches!(stage, Stage::Pour(_));

        row![
            button(text(action).size(18).font(BOLD).width(Fill).center())
                .on_press(Message::Toggle)
                .padding([13, 24])
                .width(Fill)
                .style(style::primary),
            button(text("Reset").size(18))
                .on_press_maybe(can_reset.then_some(Message::Reset))
                .padding([13, 24])
                .style(style::secondary),
        ]
        .spacing(12)
        .into()
    }

    fn footer(&self) -> Element<'_, Message> {
        let sound = if self.sound { "Sound on" } else { "Sound off" };
        row![
            text("Space start/pause   R reset")
                .size(14)
                .color(style::FOAM_SOFT)
                .width(Fill),
            button(text(sound).size(14))
                .on_press(Message::SoundToggled)
                .padding(0)
                .style(style::quiet),
        ]
        .into()
    }
}

fn setting<'a>(
    label: &'a str,
    value: String,
    slider: slider::Slider<'a, f32, Message>,
) -> Element<'a, Message> {
    column![
        row![
            text(label).size(15).width(Fill),
            text(value).size(20).font(DIGITS),
        ]
        .align_y(Alignment::Center),
        slider.height(24).style(style::recipe_slider),
    ]
    .spacing(4)
    .into()
}

fn fact<'a>(label: &'a str, portion: u16, value: String, font: Font) -> Element<'a, Message> {
    column![
        text(label).size(13).color(style::INK_SOFT),
        text(value).size(18).font(font),
    ]
    .width(FillPortion(portion))
    .into()
}

fn schedule_row<'a>(step: &Step, secs: f32, is_current: bool) -> Element<'a, Message> {
    let (color, font) = if is_current {
        (style::FOAM, BOLD)
    } else {
        (style::FOAM_SOFT, style::BODY)
    };
    column![
        row![
            text(clock(step.start)).font(DIGITS).color(color).width(56),
            text(step.name.clone()).font(font).color(color).width(Fill),
            text(format!("{:.0} ml", step.target_ml))
                .font(DIGITS)
                .color(color),
        ]
        .align_y(Alignment::Center),
        progress_bar(0.0..=1.0, step.progress(secs))
            .girth(4)
            .style(style::step_bar),
    ]
    .spacing(6)
    .into()
}

// 1 is narrower than the other digits, so without fixed cells the clock shifts every second
fn big_clock<'a>(secs: f32) -> Element<'a, Message> {
    row(clock(secs).chars().map(|c| {
        text(c)
            .size(128)
            .line_height(1.0)
            .font(DIGITS)
            .width(if c == ':' { 38 } else { 74 })
            .align_x(Alignment::Center)
            .into()
    }))
    .into()
}

fn clock(secs: f32) -> String {
    let secs = secs as u32;
    format!("{}:{:02}", secs / 60, secs % 60)
}
