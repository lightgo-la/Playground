const COIL_J_PER_K: f64 = 120.0;
const COIL_TO_BOILER_W_PER_K: f64 = 25.0;
const WATER_J_PER_ML_K: f64 = 4.186;
const BRASS_J_PER_KG_K: f64 = 380.0;
const FAULT_SOURCE_C: f64 = 165.0;
const FAULT_W_PER_K: f64 = 80.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoilerSpec {
    pub heater_w: f64,
    pub water_ml: f64,
    pub body_kg: f64,
    pub loss_w_per_k: f64,
    /// Also the inlet water temperature.
    pub ambient_c: f64,
    pub shot_ml_per_s: f64,
}

impl Default for BoilerSpec {
    fn default() -> Self {
        Self { heater_w: 1400.0, water_ml: 150.0, body_kg: 0.7, loss_w_per_k: 2.0, ambient_c: 25.0, shot_ml_per_s: 2.2 }
    }
}

impl BoilerSpec {
    fn boiler_j_per_k(&self) -> f64 {
        self.water_ml * WATER_J_PER_ML_K + self.body_kg * BRASS_J_PER_KG_K
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plant {
    pub spec: BoilerSpec,
    pub boiler_c: f64,
    pub coil_c: f64,
    pub shot: bool,
    pub overheat_fault: bool,
    pub heater_j: f64,
}

impl Plant {
    pub fn new(spec: BoilerSpec) -> Self {
        Self {
            spec,
            boiler_c: spec.ambient_c,
            coil_c: spec.ambient_c,
            shot: false,
            overheat_fault: false,
            heater_j: 0.0,
        }
    }

    pub fn step(&mut self, dt_s: f64, ssr_on: bool) {
        let heater_w = if ssr_on { self.spec.heater_w } else { 0.0 };
        let coil_w = COIL_TO_BOILER_W_PER_K * (self.coil_c - self.boiler_c);
        let above_ambient = self.boiler_c - self.spec.ambient_c;
        let mut boiler_w = coil_w - self.spec.loss_w_per_k * above_ambient;
        if self.shot {
            boiler_w -= self.spec.shot_ml_per_s * WATER_J_PER_ML_K * above_ambient;
        }
        if self.overheat_fault {
            boiler_w += FAULT_W_PER_K * (FAULT_SOURCE_C - self.boiler_c);
        }
        self.coil_c += (heater_w - coil_w) / COIL_J_PER_K * dt_s;
        self.boiler_c += boiler_w / self.spec.boiler_j_per_k() * dt_s;
        self.heater_j += heater_w * dt_s;
    }
}
