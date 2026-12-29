use embassy_time::{Duration, Instant};

use crate::PWM_WINDOW;

pub struct SlowPwm {
    window_start: Instant,
    duty: f32,
}

impl SlowPwm {
    pub fn new(now: Instant) -> Self {
        Self { window_start: now, duty: 0.0 }
    }

    pub fn set_duty(&mut self, duty: f32) {
        self.duty = duty;
    }

    pub fn duty(&self) -> f32 {
        self.duty
    }

    pub fn window_start(&self) -> Instant {
        self.window_start
    }

    pub fn poll(&mut self, now: Instant) -> bool {
        while now >= self.window_start + PWM_WINDOW {
            self.window_start += PWM_WINDOW;
        }
        now < self.window_start + self.on_time()
    }

    pub fn next_edge(&self, now: Instant) -> Instant {
        let off_at = self.window_start + self.on_time();
        if now < off_at { off_at } else { self.window_start + PWM_WINDOW }
    }

    fn on_time(&self) -> Duration {
        Duration::from_micros((self.duty * PWM_WINDOW.as_micros() as f32) as u64)
    }
}
