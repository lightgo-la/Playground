use std::cell::Cell;
use std::convert::Infallible;

use boiler_firmware::{Signals, TempSensor, mode_switch, pid_heater, temp_sensor};
use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::signal::Signal;
use embedded_hal::digital::{ErrorType, InputPin, OutputPin};
use embedded_hal_async::digital::Wait;

pub struct Pins {
    pub ntc_c: Cell<f32>,
    pub ssr_high: Cell<bool>,
    /// Pulled up, so pressed is LOW.
    button_high: Cell<bool>,
    button_edge: Signal<NoopRawMutex, bool>,
}

impl Pins {
    pub fn new(ntc_c: f32) -> Self {
        Self {
            ntc_c: Cell::new(ntc_c),
            ssr_high: Cell::new(false),
            button_high: Cell::new(true),
            button_edge: Signal::new(),
        }
    }

    pub fn set_button(&self, high: bool) {
        if self.button_high.replace(high) != high {
            self.button_edge.signal(high);
        }
    }
}

struct Ntc(&'static Pins);

impl TempSensor for Ntc {
    fn read_celsius(&mut self) -> f32 {
        self.0.ntc_c.get()
    }
}

struct Ssr(&'static Pins);

impl ErrorType for Ssr {
    type Error = Infallible;
}

impl OutputPin for Ssr {
    fn set_low(&mut self) -> Result<(), Infallible> {
        self.0.ssr_high.set(false);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Infallible> {
        self.0.ssr_high.set(true);
        Ok(())
    }
}

struct Button(&'static Pins);

impl Button {
    async fn wait_for_level(&self, high: bool) {
        while self.0.button_high.get() != high {
            self.0.button_edge.wait().await;
        }
    }

    async fn wait_for_edge(&self, to_high: bool) {
        self.0.button_edge.reset();
        while self.0.button_edge.wait().await != to_high {}
    }
}

impl ErrorType for Button {
    type Error = Infallible;
}

impl InputPin for Button {
    fn is_high(&mut self) -> Result<bool, Infallible> {
        Ok(self.0.button_high.get())
    }

    fn is_low(&mut self) -> Result<bool, Infallible> {
        Ok(!self.0.button_high.get())
    }
}

impl Wait for Button {
    async fn wait_for_high(&mut self) -> Result<(), Infallible> {
        self.wait_for_level(true).await;
        Ok(())
    }

    async fn wait_for_low(&mut self) -> Result<(), Infallible> {
        self.wait_for_level(false).await;
        Ok(())
    }

    async fn wait_for_rising_edge(&mut self) -> Result<(), Infallible> {
        self.wait_for_edge(true).await;
        Ok(())
    }

    async fn wait_for_falling_edge(&mut self) -> Result<(), Infallible> {
        self.wait_for_edge(false).await;
        Ok(())
    }

    async fn wait_for_any_edge(&mut self) -> Result<(), Infallible> {
        self.0.button_edge.reset();
        self.0.button_edge.wait().await;
        Ok(())
    }
}

// One for the UI, one for calculations. Tests start many in one process.
const BOARDS: usize = if cfg!(test) { 64 } else { 2 };

#[embassy_executor::task(pool_size = BOARDS)]
async fn temp_sensor_task(pins: &'static Pins, signals: &'static Signals) -> ! {
    temp_sensor(Ntc(pins), signals).await
}

#[embassy_executor::task(pool_size = BOARDS)]
async fn pid_heater_task(pins: &'static Pins, signals: &'static Signals) -> ! {
    pid_heater(Ssr(pins), signals).await
}

#[embassy_executor::task(pool_size = BOARDS)]
async fn mode_switch_task(pins: &'static Pins, signals: &'static Signals) -> ! {
    mode_switch(Button(pins), signals).await
}

/// Task IDs in `[temp_sensor, pid_heater, mode_switch]` order.
pub fn spawn_tasks(spawner: Spawner, pins: &'static Pins, signals: &'static Signals) -> [u32; 3] {
    const POOL: &str = "more boards than task pool slots";
    let sensor = temp_sensor_task(pins, signals).expect(POOL);
    let pid = pid_heater_task(pins, signals).expect(POOL);
    let switch = mode_switch_task(pins, signals).expect(POOL);
    let ids = [sensor.id(), pid.id(), switch.id()];
    spawner.spawn(sensor);
    spawner.spawn(pid);
    spawner.spawn(switch);
    ids
}
