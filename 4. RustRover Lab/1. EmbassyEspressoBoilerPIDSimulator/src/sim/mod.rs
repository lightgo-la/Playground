mod board;
mod calc;
mod clock;
mod plant;
#[cfg(test)]
mod tests;
mod trace;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use boiler_firmware::{Command, Gains, HeaterStatus, Mode, PWM_WINDOW, SAMPLE_PERIOD, Setpoints, Signals};
use embassy_executor::raw::Executor;
pub use log::Level;

use board::Pins;
pub use calc::{Calculated, Calculator, Report};
pub use plant::{BoilerSpec, Plant};

const PHYSICS_STEP_US: u64 = 1_000;
const BUTTON_HOLD_US: u64 = 120_000;
pub const HISTORY_S: f64 = 180.0;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub t_s: f64,
    pub boiler_c: f32,
    pub target_c: f32,
    pub duty: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    pub spec: BoilerSpec,
    pub setpoints: Setpoints,
    /// Only used by calculations.
    pub shot_s: f64,
}

impl Default for Setup {
    fn default() -> Self {
        Self { spec: BoilerSpec::default(), setpoints: Setpoints::default(), shot_s: 28.0 }
    }
}

pub struct Simulator {
    executor: &'static Executor,
    pending: &'static AtomicBool,
    signals: &'static Signals,
    pins: &'static Pins,
    task_ids: [u32; 3],
    plant: Plant,
    epoch_us: u64,
    button_release_us: Option<u64>,
    next_sample_us: u64,
    history: VecDeque<Sample>,
}

// Polling here would re-enter the executor.
#[unsafe(export_name = "__pender")]
fn pender(context: *mut ()) {
    // SAFETY: context is always the AtomicBool leaked by `Simulator::new`.
    let pending = unsafe { &*context.cast::<AtomicBool>() };
    pending.store(true, Ordering::Release);
}

impl Simulator {
    pub fn new() -> Self {
        trace::install_log();
        let plant = Plant::new(BoilerSpec::default());
        let pending: &'static AtomicBool = Box::leak(Box::default());
        let signals: &'static Signals = Box::leak(Box::new(Signals::new()));
        let pins: &'static Pins = Box::leak(Box::new(Pins::new(plant.boiler_c as f32)));
        let executor: &'static Executor =
            Box::leak(Box::new(Executor::new(std::ptr::from_ref(pending).cast_mut().cast())));
        let task_ids = board::spawn_tasks(executor.spawner(), pins, signals);
        let now = clock::now_us();
        Self {
            executor,
            pending,
            signals,
            pins,
            task_ids,
            plant,
            epoch_us: now,
            button_release_us: None,
            next_sample_us: now,
            history: VecDeque::new(),
        }
    }

    /// Pending signals are handled even when `dt` is zero.
    pub fn advance(&mut self, dt: Duration) {
        let end = clock::now_us() + dt.as_micros() as u64;
        let mut now = clock::now_us();
        let mut next_alarm = self.run_executor();
        while now < end {
            let release = self.button_release_us.unwrap_or(u64::MAX);
            let event = next_alarm.min(release);
            let next = end.min(now + PHYSICS_STEP_US).min(event);
            self.plant.step((next - now) as f64 / 1e6, self.pins.ssr_high.get());
            clock::set_now_us(next);
            now = next;
            if now == event {
                if now == release {
                    self.pins.set_button(true);
                    self.button_release_us = None;
                }
                self.pins.ntc_c.set(self.plant.boiler_c as f32);
                next_alarm = self.run_executor();
            }
            if now >= self.next_sample_us {
                self.record(now);
            }
        }
    }

    /// Returns the next alarm time.
    fn run_executor(&self) -> u64 {
        loop {
            let next_alarm = clock::fire_alarms();
            if !self.pending.swap(false, Ordering::Acquire) {
                return next_alarm;
            }
            // SAFETY: the executor is only polled here, on its own thread, and never re-entered.
            unsafe { self.executor.poll() };
        }
    }

    fn record(&mut self, now: u64) {
        self.next_sample_us = now + SAMPLE_PERIOD.as_micros();
        let status = self.status();
        let t_s = self.elapsed_s();
        self.history.push_back(Sample {
            t_s,
            boiler_c: self.plant.boiler_c as f32,
            target_c: status.target_c,
            duty: status.duty,
        });
        while self.history.front().is_some_and(|sample| sample.t_s < t_s - HISTORY_S) {
            self.history.pop_front();
        }
    }

    pub fn press_mode_button(&mut self) {
        if self.button_release_us.is_none() {
            self.pins.set_button(false);
            self.button_release_us = Some(clock::now_us() + BUTTON_HOLD_US);
        }
    }

    pub fn set_shot(&mut self, on: bool) {
        self.plant.shot = on;
    }

    pub fn set_overheat_fault(&mut self, on: bool) {
        self.plant.overheat_fault = on;
    }

    pub fn set_gains(&mut self, gains: Gains) {
        self.signals.gains.signal(gains);
    }

    pub fn apply(&mut self, setup: &Setup) {
        self.plant.spec = setup.spec;
        self.signals.setpoints.signal(setup.setpoints);
    }

    pub fn clear_cutoff(&mut self) {
        self.signals.command.signal(Command::ClearCutoff);
    }

    pub fn preheat(&mut self) {
        self.plant.boiler_c = 90.0;
        self.plant.coil_c = 94.0;
        self.pins.ntc_c.set(90.0);
        self.signals.command.signal(Command::ResetPid);
    }

    pub fn reset(&mut self) {
        self.plant = Plant::new(self.plant.spec);
        self.pins.ntc_c.set(self.plant.boiler_c as f32);
        self.epoch_us = clock::now_us();
        self.next_sample_us = self.epoch_us;
        self.history.clear();
        self.signals.command.signal(Command::Restart);
    }

    pub fn status(&self) -> HeaterStatus {
        self.signals.status()
    }

    pub fn mode(&self) -> Mode {
        self.signals.mode()
    }

    pub fn plant(&self) -> &Plant {
        &self.plant
    }

    pub fn history(&self) -> &VecDeque<Sample> {
        &self.history
    }

    pub fn elapsed_s(&self) -> f64 {
        (clock::now_us() - self.epoch_us) as f64 / 1e6
    }

    pub fn pwm_phase_ms(&self) -> f32 {
        let elapsed = clock::now_us().saturating_sub(self.status().window_start.as_micros());
        elapsed.min(PWM_WINDOW.as_micros()) as f32 / 1000.0
    }

    /// In `[temp_sensor, pid_heater, mode_switch]` order.
    pub fn task_polls(&self) -> [u64; 3] {
        self.task_ids.map(trace::polls)
    }

    pub fn take_logs(&mut self) -> Vec<(Level, String)> {
        trace::take_logs()
    }
}
