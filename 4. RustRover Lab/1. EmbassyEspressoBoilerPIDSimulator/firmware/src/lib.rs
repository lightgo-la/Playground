#![no_std]

mod pid;
mod pwm;
mod tasks;

pub use pid::{Gains, Pid, Terms};
pub use pwm::SlowPwm;
pub use tasks::{Command, HeaterStatus, Mode, Setpoints, Signals, TempSensor, mode_switch, pid_heater, temp_sensor};

use embassy_time::Duration;

pub const BREW_TARGET_C: f32 = 93.0;
pub const STEAM_TARGET_C: f32 = 135.0;
pub const SAFETY_CUTOFF_C: f32 = 145.0;

pub const SAMPLE_PERIOD: Duration = Duration::from_millis(200);
pub const PWM_WINDOW: Duration = Duration::from_millis(1000);
pub const DEBOUNCE: Duration = Duration::from_millis(50);

/// In % of heater output.
pub const INTEGRAL_LIMIT: f32 = 20.0;
