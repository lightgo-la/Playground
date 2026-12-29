use core::convert::Infallible;

use embassy_futures::select::{Either, Either3, select, select3};
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Instant, Ticker, Timer};
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async::digital::Wait;
use log::{debug, info, warn};

use crate::{BREW_TARGET_C, DEBOUNCE, Gains, Pid, SAFETY_CUTOFF_C, SAMPLE_PERIOD, STEAM_TARGET_C, SlowPwm, Terms};

pub trait TempSensor {
    fn read_celsius(&mut self) -> f32;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    ResetPid,
    /// Ignored while still above the cutoff temperature.
    ClearCutoff,
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Brew,
    Steam,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setpoints {
    pub brew_c: f32,
    pub steam_c: f32,
}

impl Default for Setpoints {
    fn default() -> Self {
        Self { brew_c: BREW_TARGET_C, steam_c: STEAM_TARGET_C }
    }
}

impl Setpoints {
    pub fn target_c(&self, mode: Mode) -> f32 {
        match mode {
            Mode::Brew => self.brew_c,
            Mode::Steam => self.steam_c,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HeaterStatus {
    pub target_c: f32,
    pub terms: Terms,
    pub duty: f32,
    pub ssr_on: bool,
    pub cutoff_latched: bool,
    pub window_start: Instant,
}

pub struct Signals {
    pub boiler_temp: Signal<CriticalSectionRawMutex, f32>,
    pub target_temp: Signal<CriticalSectionRawMutex, f32>,
    pub setpoints: Signal<CriticalSectionRawMutex, Setpoints>,
    pub gains: Signal<CriticalSectionRawMutex, Gains>,
    pub command: Signal<CriticalSectionRawMutex, Command>,
    mode: Mutex<CriticalSectionRawMutex, Mode>,
    status: Mutex<CriticalSectionRawMutex, HeaterStatus>,
}

impl Signals {
    pub const fn new() -> Self {
        Self {
            boiler_temp: Signal::new(),
            target_temp: Signal::new(),
            setpoints: Signal::new(),
            gains: Signal::new(),
            command: Signal::new(),
            mode: Mutex::new(Mode::Brew),
            status: Mutex::new(HeaterStatus {
                target_c: BREW_TARGET_C,
                terms: Terms { p: 0.0, i: 0.0, d: 0.0 },
                duty: 0.0,
                ssr_on: false,
                cutoff_latched: false,
                window_start: Instant::from_ticks(0),
            }),
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode.lock(|mode| *mode)
    }

    pub fn status(&self) -> HeaterStatus {
        self.status.lock(|status| *status)
    }
}

impl Default for Signals {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn temp_sensor(mut sensor: impl TempSensor, signals: &Signals) -> ! {
    let mut ticker = Ticker::every(SAMPLE_PERIOD);
    loop {
        signals.boiler_temp.signal(sensor.read_celsius());
        ticker.next().await;
    }
}

pub async fn mode_switch(mut button: impl InputPin<Error = Infallible> + Wait, signals: &Signals) -> ! {
    let mut mode = Mode::Brew;
    let mut setpoints = Setpoints::default();
    loop {
        if let Either::Second(changed) = select(button.wait_for_falling_edge(), signals.setpoints.wait()).await {
            if changed.target_c(mode) != setpoints.target_c(mode) {
                signals.target_temp.signal(changed.target_c(mode));
            }
            setpoints = changed;
            continue;
        }
        debug!("PIN_14 falling edge interrupt detected (50ms debounce started)");
        Timer::after(DEBOUNCE).await;
        let Ok(still_pressed) = button.is_low();
        if !still_pressed {
            debug!("PIN_14 released within 50ms, ignored as bounce");
            continue;
        }
        mode = match mode {
            Mode::Brew => Mode::Steam,
            Mode::Steam => Mode::Brew,
        };
        signals.mode.lock(|current| *current = mode);
        let target = setpoints.target_c(mode);
        signals.target_temp.signal(target);
        info!("PIN_14 debounce complete → TARGET_TEMP.signal({target:.1}°C)");
    }
}

pub async fn pid_heater(ssr: impl OutputPin<Error = Infallible>, signals: &Signals) -> ! {
    let mut heater = Heater {
        ssr,
        pid: Pid::default(),
        pwm: SlowPwm::new(Instant::now()),
        target_c: BREW_TARGET_C,
        measured_c: f32::NAN,
        terms: Terms::default(),
        cutoff_latched: false,
    };
    loop {
        let edge = Timer::at(heater.pwm.next_edge(Instant::now()));
        match select3(signals.command.wait(), signals.boiler_temp.wait(), edge).await {
            Either3::First(command) => heater.command(command),
            Either3::Second(measured_c) => {
                if let Some(gains) = signals.gains.try_take() {
                    heater.pid.gains = gains;
                }
                if let Some(target_c) = signals.target_temp.try_take() {
                    heater.set_target(target_c);
                }
                heater.sample(measured_c);
            }
            Either3::Third(()) => {}
        }
        let status = heater.drive_ssr();
        signals.status.lock(|current| *current = status);
    }
}

struct Heater<S> {
    ssr: S,
    pid: Pid,
    pwm: SlowPwm,
    target_c: f32,
    measured_c: f32,
    terms: Terms,
    cutoff_latched: bool,
}

impl<S: OutputPin<Error = Infallible>> Heater<S> {
    fn set_target(&mut self, target_c: f32) {
        self.target_c = target_c;
        self.pid.reset_integral();
        info!("Target setpoint updated: {target_c:.1}°C (integral reset)");
    }

    fn sample(&mut self, measured_c: f32) {
        self.measured_c = measured_c;
        if !below_cutoff(measured_c) && !self.cutoff_latched {
            self.cutoff_latched = true;
            warn!(
                "OVERHEAT FAULT ({measured_c:.1}°C >= {SAFETY_CUTOFF_C:.1}°C)! SAFETY_CUTOFF_C triggered, SSR forced LOW."
            );
        }
        if self.cutoff_latched {
            self.heater_off();
        } else {
            self.terms = self.pid.update(self.target_c, measured_c, SAMPLE_PERIOD.as_millis() as f32 / 1000.0);
            self.pwm.set_duty(self.terms.duty());
        }
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::ResetPid => self.pid.reset(),
            Command::ClearCutoff if !self.cutoff_latched => {}
            Command::ClearCutoff if !below_cutoff(self.measured_c) => {
                warn!("Current temp ({:.1}°C) is still above cutoff threshold. Cool down first.", self.measured_c)
            }
            Command::ClearCutoff => {
                self.cutoff_latched = false;
                self.pid.reset();
                info!("Safety cutoff cleared → PID heater control resumed");
            }
            Command::Restart => {
                self.cutoff_latched = false;
                self.heater_off();
                self.pwm = SlowPwm::new(Instant::now());
            }
        }
    }

    fn heater_off(&mut self) {
        self.pid.reset();
        self.terms = Terms::default();
        self.pwm.set_duty(0.0);
    }

    fn drive_ssr(&mut self) -> HeaterStatus {
        let ssr_on = self.pwm.poll(Instant::now()) && !self.cutoff_latched;
        let Ok(()) = self.ssr.set_state(ssr_on.into());
        HeaterStatus {
            target_c: self.target_c,
            terms: self.terms,
            duty: self.pwm.duty(),
            ssr_on,
            cutoff_latched: self.cutoff_latched,
            window_start: self.pwm.window_start(),
        }
    }
}

// Don't rewrite as `!(temp_c >= SAFETY_CUTOFF_C)`: NaN from a broken sensor would pass as safe.
fn below_cutoff(temp_c: f32) -> bool {
    temp_c < SAFETY_CUTOFF_C
}
