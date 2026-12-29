use crate::INTEGRAL_LIMIT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gains {
    pub kp: f32,
    pub ki: f32,
    pub kd: f32,
}

impl Default for Gains {
    fn default() -> Self {
        Self { kp: 8.0, ki: 0.2, kd: 1.5 }
    }
}

/// In % of heater output.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Terms {
    pub p: f32,
    pub i: f32,
    pub d: f32,
}

impl Terms {
    pub fn duty(&self) -> f32 {
        ((self.p + self.i + self.d) / 100.0).clamp(0.0, 1.0)
    }
}

#[derive(Default)]
pub struct Pid {
    pub gains: Gains,
    integral: f32,
    previous: Option<f32>,
}

impl Pid {
    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.previous = None;
    }

    pub fn reset_integral(&mut self) {
        self.integral = 0.0;
    }

    pub fn update(&mut self, target: f32, measured: f32, dt_s: f32) -> Terms {
        let error = target - measured;
        self.integral = if self.gains.ki == 0.0 {
            0.0
        } else {
            (self.integral + self.gains.ki * error * dt_s).clamp(-INTEGRAL_LIMIT, INTEGRAL_LIMIT)
        };
        // Differentiating the error would kick the D term on setpoint changes.
        let rate = self.previous.map_or(0.0, |previous| (measured - previous) / dt_s);
        self.previous = Some(measured);
        Terms { p: self.gains.kp * error, i: self.integral, d: -self.gains.kd * rate }
    }
}
