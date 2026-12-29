use crate::barista::{self, Suggestion};
use crate::recipe::Recipe;
use crate::settings::{Settings, Store};
use crate::sound::Chime;
use anthropic::Client;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{self, operation};
use iced::{Size, Subscription, Task};
use std::time::{Duration, Instant};

pub const MIN_SIZE: Size = Size::new(820.0, 640.0);
const TICK: Duration = Duration::from_millis(33);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Ready,
    Pour(usize),
    Done,
}

#[derive(Debug, Clone)]
pub enum Message {
    GramsChanged(f32),
    RatioChanged(f32),
    Toggle,
    Reset,
    Tick(Instant),
    RequestChanged(String),
    Ask,
    Suggested(Result<Suggestion, String>),
    SwapDefault,
    SoundToggled,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Advice {
    None,
    Waiting,
    Given(String),
    Failed(String),
}

/// What pressing the default-recipe button will do
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Swap {
    ToDefault,
    Undo,
}

pub struct App {
    pub recipe: Recipe,
    pub elapsed: Duration,
    pub request: String,
    pub advice: Advice,
    pub sound: bool,
    last_tick: Option<Instant>,
    /// A recipe that arrived mid-brew. Used from the next cup on.
    next_recipe: Option<Recipe>,
    /// The recipe that was in use before switching to the default
    set_aside: Option<Recipe>,
    store: Store,
    saved: Settings,
    client: Option<Client>,
}

impl App {
    pub fn new() -> Self {
        Self::open(Store::user())
    }

    fn open(store: Store) -> Self {
        let saved = store.load();
        Self {
            recipe: saved.recipe.clone(),
            elapsed: Duration::ZERO,
            request: String::new(),
            advice: Advice::None,
            sound: saved.sound,
            last_tick: None,
            next_recipe: None,
            set_aside: None,
            store,
            saved,
            client: Client::from_env().ok(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let before = self.stage();
        let task = self.handle(message);

        if self.sound
            && let Some(chime) = Chime::between(before, self.stage())
        {
            chime.play();
        }
        self.save_changes();
        task
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::GramsChanged(grams) => self.recipe.grams = grams,
            Message::RatioChanged(ratio) => self.recipe.ratio = ratio,
            Message::Toggle => self.toggle(Instant::now()),
            Message::Reset => self.reset(),
            Message::Tick(now) => self.advance(now),
            Message::RequestChanged(request) => self.request = request,
            Message::Ask => return self.ask(),
            Message::Suggested(result) => self.receive(result),
            Message::SwapDefault => self.swap_default(),
            Message::SoundToggled => self.sound = !self.sound,
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let keys = keyboard::listen().filter_map(shortcut);
        if !self.is_running() {
            return keys;
        }
        let tick = iced::time::every(TICK).map(Message::Tick);
        Subscription::batch([keys, tick])
    }

    pub fn is_running(&self) -> bool {
        self.last_tick.is_some()
    }

    pub fn stage(&self) -> Stage {
        if self.elapsed.is_zero() && !self.is_running() {
            return Stage::Ready;
        }
        let secs = self.elapsed.as_secs_f32();
        self.recipe
            .steps()
            .iter()
            .position(|step| secs < step.end)
            .map_or(Stage::Done, Stage::Pour)
    }

    pub fn swap(&self) -> Option<Swap> {
        if self.stage() != Stage::Ready {
            None
        } else if self.recipe != Recipe::default() {
            Some(Swap::ToDefault)
        } else {
            self.set_aside.is_some().then_some(Swap::Undo)
        }
    }

    pub fn can_ask(&self) -> bool {
        self.advice != Advice::Waiting && !matches!(self.stage(), Stage::Pour(_))
    }

    fn toggle(&mut self, now: Instant) {
        if self.stage() == Stage::Done {
            self.reset();
        } else if self.is_running() {
            self.advance(now);
            self.last_tick = None;
        } else {
            self.last_tick = Some(now);
        }
    }

    fn reset(&mut self) {
        self.elapsed = Duration::ZERO;
        self.last_tick = None;
        if let Some(recipe) = self.next_recipe.take() {
            self.recipe = recipe;
        }
    }

    // Counting ticks would lose a fraction of a second on every pause, so add the real time
    fn advance(&mut self, now: Instant) {
        let Some(last) = self.last_tick else { return };
        self.elapsed += now.saturating_duration_since(last);
        self.last_tick = Some(now.max(last));

        let end = self.recipe.duration();
        if self.elapsed >= end {
            self.elapsed = end;
            self.last_tick = None;
        }
    }

    fn swap_default(&mut self) {
        match self.swap() {
            Some(Swap::ToDefault) => self.set_aside = Some(std::mem::take(&mut self.recipe)),
            Some(Swap::Undo) => self.recipe = self.set_aside.take().unwrap_or_default(),
            None => {}
        }
    }

    fn save_changes(&mut self) {
        let settings = Settings {
            // A recipe waiting for the next cup is the one to keep if the app closes now
            recipe: self.next_recipe.as_ref().unwrap_or(&self.recipe).clone(),
            sound: self.sound,
        };
        if settings == self.saved {
            return;
        }
        if self.store.save(&settings).is_err() && self.advice != Advice::Waiting {
            self.advice = Advice::Failed("Couldn't save the recipe to disk.".to_string());
        }
        self.saved = settings;
    }

    fn ask(&mut self) -> Task<Message> {
        let request = self.request.trim().to_string();
        if request.is_empty() || !self.can_ask() {
            return Task::none();
        }
        let Some(client) = self.client.clone() else {
            self.advice = Advice::Failed("Couldn't read the API settings.".to_string());
            return Task::none();
        };
        self.advice = Advice::Waiting;

        Task::batch([
            // Focusing a missing id releases the input, so Space controls the timer again
            operation::focus(widget::Id::unique()),
            Task::perform(
                barista::suggest(client, self.recipe.clone(), request),
                Message::Suggested,
            ),
        ])
    }

    fn receive(&mut self, result: Result<Suggestion, String>) {
        match result {
            Ok(Suggestion { recipe, reason }) => {
                self.request.clear();
                self.next_recipe = Some(recipe);
                if matches!(self.stage(), Stage::Pour(_)) {
                    self.advice = Advice::Given(format!("{reason} Starts with your next cup."));
                } else {
                    self.advice = Advice::Given(reason);
                    self.reset();
                }
            }
            Err(error) => self.advice = Advice::Failed(error),
        }
    }
}

fn shortcut(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed {
        key,
        modifiers,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };
    if modifiers.command() || modifiers.alt() {
        return None;
    }
    match key.as_ref() {
        Key::Named(Named::Space) => Some(Message::Toggle),
        // The R key types ㄱ on a Korean layout
        Key::Character("r" | "R" | "ㄱ") => Some(Message::Reset),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Pour;
    use crate::settings::tests::TempStore;

    fn secs(secs: f32) -> Duration {
        Duration::from_secs_f32(secs)
    }

    fn five_steps() -> Recipe {
        Recipe {
            grams: 30.0,
            pours: [0.4, 0.6, 0.8, 1.0]
                .map(|share| Pour { share, secs: 40.0 })
                .to_vec(),
            ..Recipe::default()
        }
    }

    #[test]
    fn stages_follow_the_schedule() {
        let mut app = App::open(Store::none());
        let start = Instant::now();
        assert_eq!(app.stage(), Stage::Ready);

        app.toggle(start);
        assert_eq!(app.stage(), Stage::Pour(0));
        for (at, stage) in [
            (44.9, Stage::Pour(0)),
            (45.0, Stage::Pour(1)),
            (105.0, Stage::Pour(2)),
            (149.9, Stage::Pour(2)),
            (150.0, Stage::Done),
        ] {
            app.advance(start + secs(at));
            assert_eq!(app.stage(), stage, "{at}");
        }
        assert!(!app.is_running());

        app.toggle(start + secs(200.0));
        assert_eq!(app.stage(), Stage::Ready);
    }

    #[test]
    fn pausing_keeps_fractions_of_a_second() {
        let mut app = App::open(Store::none());
        let mut now = Instant::now();
        for _ in 0..10 {
            app.toggle(now);
            now += secs(0.5);
            app.toggle(now);
            now += secs(3.0);
        }
        assert_eq!(app.elapsed, secs(5.0));
    }

    #[test]
    fn suggestion_waits_until_the_current_brew_is_over() {
        let mut app = App::open(Store::none());
        let suggestion = Suggestion {
            recipe: five_steps(),
            reason: "Made it stronger.".into(),
        };

        app.toggle(Instant::now());
        app.receive(Ok(suggestion.clone()));
        assert_eq!(app.recipe, Recipe::default());
        app.reset();
        assert_eq!(app.recipe, suggestion.recipe);

        let mut app = App::open(Store::none());
        app.receive(Ok(suggestion.clone()));
        assert_eq!(app.recipe, suggestion.recipe);
        assert_eq!(app.stage(), Stage::Ready);
    }

    #[test]
    fn failed_request_keeps_the_text_and_recipe() {
        let mut app = App::open(Store::none());
        app.request = "brighter".into();
        app.receive(Err("no connection".into()));
        assert_eq!(app.request, "brighter");
        assert_eq!(app.recipe, Recipe::default());
        assert!(app.can_ask());
    }

    #[test]
    fn recipe_and_sound_come_back_after_a_restart() {
        let temp = TempStore::new("app");
        let mut app = App::open(temp.store());
        let _ = app.update(Message::GramsChanged(25.0));
        let _ = app.update(Message::SoundToggled);

        let app = App::open(temp.store());
        assert_eq!(app.recipe.grams, 25.0);
        assert!(!app.sound);
    }

    #[test]
    fn suggestion_for_the_next_cup_is_saved_right_away() {
        let temp = TempStore::new("next");
        let mut app = App::open(temp.store());
        app.toggle(Instant::now());
        let _ = app.update(Message::Suggested(Ok(Suggestion {
            recipe: five_steps(),
            reason: String::new(),
        })));
        assert_eq!(app.recipe, Recipe::default());
        assert_eq!(App::open(temp.store()).recipe, five_steps());
    }

    #[test]
    fn default_recipe_can_be_undone() {
        let mut app = App::open(Store::none());
        assert_eq!(app.swap(), None);

        app.recipe = five_steps();
        app.swap_default();
        assert_eq!(app.recipe, Recipe::default());
        app.swap_default();
        assert_eq!(app.recipe, five_steps());

        app.toggle(Instant::now());
        app.swap_default();
        assert_eq!(app.recipe, five_steps());
    }

    mod screen {
        use super::*;
        use iced::event::Status;
        use iced::{Event, Rectangle, Settings};
        use iced_test::Simulator;
        use iced_test::core::input_method;

        fn open(app: &App) -> Simulator<'_, Message> {
            let settings = Settings {
                default_font: crate::style::BODY,
                ..Settings::default()
            };
            Simulator::with_size(settings, MIN_SIZE, app.view())
        }

        fn click(app: &mut App, label: &str) {
            let mut screen = open(app);
            screen.click(label).unwrap();
            let messages: Vec<_> = screen.into_messages().collect();
            for message in messages {
                let _ = app.update(message);
            }
        }

        #[test]
        fn buttons_drive_the_timer() {
            let mut app = App::open(Store::none());
            click(&mut app, "Reset");
            assert_eq!(app.stage(), Stage::Ready);
            click(&mut app, "Start");
            assert!(app.is_running());
            click(&mut app, "Pause");
            assert!(!app.is_running());
            click(&mut app, "Reset");
            assert_eq!(app.stage(), Stage::Ready);
        }

        #[test]
        fn sound_and_default_buttons_switch_back_and_forth() {
            let mut app = App::open(Store::none());
            click(&mut app, "Sound on");
            assert!(!app.sound);
            click(&mut app, "Sound off");
            assert!(app.sound);

            app.recipe = five_steps();
            click(&mut app, "Default");
            assert_eq!(app.recipe, Recipe::default());
            click(&mut app, "Undo");
            assert_eq!(app.recipe, five_steps());
        }

        #[test]
        fn typing_a_request_does_not_touch_the_timer() {
            let app = App::open(Store::none());
            let mut screen = open(&app);
            screen
                .click(widget::Id::new(crate::view::REQUEST_ID))
                .unwrap();

            for event in iced_test::simulator::typewrite("r ") {
                let status = screen.simulate([event.clone()])[0];
                if let (Event::Keyboard(event), Status::Ignored) = (event, status) {
                    assert!(shortcut(event).is_none());
                }
            }
            let hangul = input_method::Event::Commit("산뜻".to_string());
            screen.simulate([Event::InputMethod(hangul)]);

            let typed: Vec<_> = screen
                .into_messages()
                .map(|message| match message {
                    Message::RequestChanged(text) => text,
                    other => panic!("{other:?}"),
                })
                .collect();
            assert_eq!(typed, ["r", "r ", "r 산뜻"]);
        }

        #[test]
        fn ai_use_is_shown_before_and_after_asking() {
            let mut app = App::open(Store::none());
            assert!(open(&app).find("Ask AI").is_ok());
            assert!(open(&app).find(crate::view::AI_NOTICE).is_ok());

            app.advice = Advice::Given("Made it stronger.".into());
            assert!(open(&app).find("AI suggestion: Made it stronger.").is_ok());
            assert!(open(&app).find(crate::view::AI_NOTICE).is_ok());
        }

        #[test]
        fn everything_fits_in_the_smallest_window() {
            let mut app = App::open(Store::none());
            app.recipe = five_steps();
            app.advice = Advice::Given("Stronger and sweeter. ".repeat(9));
            app.elapsed = secs(50.0);
            let mut screen = open(&app);
            for label in [
                "Reset",
                "Resume",
                "Pour 4",
                "Coffee",
                "Water",
                "Default",
                "Sound on",
                "Ask AI",
                crate::view::AI_NOTICE,
            ] {
                let bounds = screen.find(label).unwrap().bounds();
                let window = Rectangle::with_size(MIN_SIZE);
                assert!(bounds.is_within(&window), "{label} {bounds:?}");
            }
        }
    }
}
