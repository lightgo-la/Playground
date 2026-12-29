use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use boiler_firmware::{Gains, Mode};

use super::{Setup, Simulator};

const STEP: Duration = Duration::from_millis(100);
const REACHED_C: f64 = 1.0;
const SETTLED_C: f64 = 0.5;
const HEAT_LIMIT_S: f64 = 3600.0;
const HOLD_S: f64 = 300.0;
const STEADY_S: f64 = 60.0;
const RECOVERY_LIMIT_S: f64 = 300.0;
const STEAM_LIMIT_S: f64 = 1800.0;

/// `None` means not reached within the time limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    pub heat_up_s: Option<f64>,
    pub heat_up_wh: Option<f64>,
    pub overshoot_c: f64,
    pub settle_s: Option<f64>,
    pub steady_error_c: f64,
    pub hold_w: f64,
    pub shot_drop_c: f64,
    pub recovery_s: Option<f64>,
    pub to_steam_s: Option<f64>,
    pub cutoff_tripped: bool,
}

pub fn calculate(sim: &mut Simulator, setup: &Setup, gains: Gains) -> Report {
    if sim.mode() == Mode::Steam {
        toggle_mode(sim);
    }
    sim.apply(setup);
    sim.set_gains(gains);
    sim.reset();
    sim.advance(Duration::ZERO);

    let brew_c = f64::from(setup.setpoints.brew_c);
    let steam_c = f64::from(setup.setpoints.steam_c);
    let mut cutoff_tripped = false;

    let heat_up_s = run_until(sim, HEAT_LIMIT_S, |sim| sim.plant().boiler_c >= brew_c - REACHED_C);
    let heat_up_wh = heat_up_s.map(|_| sim.plant().heater_j / 3600.0);

    let mut hold = Watch::new(sim, brew_c);
    hold.run(sim, HOLD_S - STEADY_S);
    let joules_before = sim.plant().heater_j;
    let mut steady = Watch::new(sim, brew_c);
    steady.run(sim, STEADY_S);
    let hold_w = (sim.plant().heater_j - joules_before) / STEADY_S;
    let settle_s = if steady.last_outside_s.is_some() || heat_up_s.is_none() {
        None
    } else {
        Some(hold.last_outside_s.unwrap_or(hold.start_s))
    };
    cutoff_tripped |= sim.status().cutoff_latched;

    let before_shot_c = sim.plant().boiler_c;
    sim.set_shot(true);
    let mut shot = Watch::new(sim, brew_c);
    shot.run(sim, setup.shot_s);
    sim.set_shot(false);
    let mut recovery = Watch::new(sim, brew_c);
    recovery.run(sim, RECOVERY_LIMIT_S);
    let recovered = heat_up_s.is_some() && (sim.plant().boiler_c - brew_c).abs() <= SETTLED_C;
    let recovery_s = recovered.then(|| recovery.last_outside_s.map_or(0.0, |last| last - recovery.start_s));
    cutoff_tripped |= sim.status().cutoff_latched;

    toggle_mode(sim);
    let to_steam_s = run_until(sim, STEAM_LIMIT_S, |sim| sim.plant().boiler_c >= steam_c - REACHED_C);
    Watch::new(sim, steam_c).run(sim, STEADY_S);
    cutoff_tripped |= sim.status().cutoff_latched;

    Report {
        heat_up_s,
        heat_up_wh,
        overshoot_c: (hold.max_c.max(steady.max_c) - brew_c).max(0.0),
        settle_s,
        steady_error_c: steady.mean_c() - brew_c,
        hold_w,
        shot_drop_c: (before_shot_c - shot.min_c.min(recovery.min_c)).max(0.0),
        recovery_s,
        to_steam_s,
        cutoff_tripped,
    }
}

/// Waits out the debounce and the next temperature sample.
fn toggle_mode(sim: &mut Simulator) {
    sim.press_mode_button();
    sim.advance(Duration::from_millis(400));
}

fn run_until(sim: &mut Simulator, limit_s: f64, done: impl Fn(&Simulator) -> bool) -> Option<f64> {
    let start_s = sim.elapsed_s();
    while sim.elapsed_s() - start_s < limit_s {
        if done(sim) {
            return Some(sim.elapsed_s() - start_s);
        }
        sim.advance(STEP);
    }
    None
}

struct Watch {
    target_c: f64,
    start_s: f64,
    max_c: f64,
    min_c: f64,
    sum_c: f64,
    count: u32,
    last_outside_s: Option<f64>,
}

impl Watch {
    fn new(sim: &Simulator, target_c: f64) -> Self {
        Self {
            target_c,
            start_s: sim.elapsed_s(),
            max_c: f64::MIN,
            min_c: f64::MAX,
            sum_c: 0.0,
            count: 0,
            last_outside_s: None,
        }
    }

    fn run(&mut self, sim: &mut Simulator, seconds: f64) {
        let end_s = sim.elapsed_s() + seconds;
        while sim.elapsed_s() < end_s {
            sim.advance(STEP);
            let boiler_c = sim.plant().boiler_c;
            self.max_c = self.max_c.max(boiler_c);
            self.min_c = self.min_c.min(boiler_c);
            self.sum_c += boiler_c;
            self.count += 1;
            if (boiler_c - self.target_c).abs() > SETTLED_C {
                self.last_outside_s = Some(sim.elapsed_s());
            }
        }
    }

    fn mean_c(&self) -> f64 {
        self.sum_c / f64::from(self.count.max(1))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Calculated {
    pub setup: Setup,
    pub gains: Gains,
    pub report: Report,
}

pub struct Calculator {
    requests: Sender<(Setup, Gains)>,
    results: Receiver<Calculated>,
    running: bool,
}

impl Calculator {
    /// `done` is called on the worker thread after each calculation.
    pub fn new(done: impl Fn() + Send + 'static) -> Self {
        let (requests, inbox) = mpsc::channel::<(Setup, Gains)>();
        let (outbox, results) = mpsc::channel();
        std::thread::spawn(move || {
            let mut sim = Simulator::new();
            for (setup, gains) in inbox {
                let report = calculate(&mut sim, &setup, gains);
                sim.take_logs();
                if outbox.send(Calculated { setup, gains, report }).is_err() {
                    break;
                }
                done();
            }
        });
        Self { requests, results, running: false }
    }

    pub fn start(&mut self, setup: Setup, gains: Gains) {
        self.running = self.requests.send((setup, gains)).is_ok();
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn poll(&mut self) -> Option<Calculated> {
        let result = self.results.try_recv().ok()?;
        self.running = false;
        Some(result)
    }
}
