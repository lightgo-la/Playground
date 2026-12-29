use std::ops::RangeInclusive;
use std::time::Duration;

pub const GRAMS: RangeInclusive<f32> = 10.0..=40.0;
pub const RATIO: RangeInclusive<f32> = 12.0..=18.0;
const CELSIUS: RangeInclusive<u32> = 80..=100;
const STEP_SECS: RangeInclusive<f32> = 1.0..=600.0;
const MAX_POURS: usize = 4;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Grind {
    Fine,
    MediumFine,
    Medium,
    MediumCoarse,
    Coarse,
}

impl Grind {
    pub fn label(self) -> &'static str {
        match self {
            Grind::Fine => "Fine",
            Grind::MediumFine => "Medium-fine",
            Grind::Medium => "Medium",
            Grind::MediumCoarse => "Medium-coarse",
            Grind::Coarse => "Coarse",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pour {
    /// Cumulative water up to this pour, as a share of the total
    pub share: f32,
    pub secs: f32,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Recipe {
    pub grams: f32,
    pub ratio: f32,
    pub celsius: u32,
    pub grind: Grind,
    /// Bloom water, as a multiple of the dose
    pub bloom_ratio: f32,
    pub bloom_secs: f32,
    pub pours: Vec<Pour>,
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            grams: 20.0,
            ratio: 15.0,
            celsius: 93,
            grind: Grind::Medium,
            bloom_ratio: 2.0,
            bloom_secs: 45.0,
            pours: vec![
                Pour {
                    share: 0.6,
                    secs: 60.0,
                },
                Pour {
                    share: 1.0,
                    secs: 45.0,
                },
            ],
        }
    }
}

/// One step on the timer, worked out in seconds and ml
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub target_ml: f32,
}

impl Step {
    pub fn progress(&self, secs: f32) -> f32 {
        ((secs - self.start) / (self.end - self.start)).clamp(0.0, 1.0)
    }
}

impl Recipe {
    pub fn total_ml(&self) -> f32 {
        self.grams * self.ratio
    }

    pub fn duration(&self) -> Duration {
        let pours: f32 = self.pours.iter().map(|pour| pour.secs).sum();
        Duration::from_secs_f32(self.bloom_secs + pours)
    }

    pub fn steps(&self) -> Vec<Step> {
        let mut steps = vec![Step {
            name: "Bloom".to_string(),
            start: 0.0,
            end: self.bloom_secs,
            target_ml: self.grams * self.bloom_ratio,
        }];
        let mut start = self.bloom_secs;
        for (i, pour) in self.pours.iter().enumerate() {
            let end = start + pour.secs;
            steps.push(Step {
                name: format!("Pour {}", i + 1),
                start,
                end,
                target_ml: self.total_ml() * pour.share,
            });
            start = end;
        }
        steps
    }

    /// What the scale should read at `secs` seconds
    pub fn poured_ml(&self, secs: f32) -> f32 {
        let mut before = 0.0;
        let mut poured = 0.0;
        for step in self.steps() {
            poured += (step.target_ml - before) * step.progress(secs);
            before = step.target_ml;
        }
        poured
    }

    /// Whether every value is in range and the water rises with each step up to the total.
    /// The bloom has to stay below the first pour even with the ratio slider at its lowest.
    pub fn is_brewable(&self) -> bool {
        let in_range = GRAMS.contains(&self.grams)
            && RATIO.contains(&self.ratio)
            && CELSIUS.contains(&self.celsius)
            && self.bloom_ratio > 0.0
            && STEP_SECS.contains(&self.bloom_secs)
            && self.pours.len() <= MAX_POURS;
        if !in_range {
            return false;
        }

        let mut last = self.bloom_ratio / RATIO.start();
        for pour in &self.pours {
            if pour.share <= last || !STEP_SECS.contains(&pour.secs) {
                return false;
            }
            last = pour.share;
        }
        last == 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_recipe_in_ml_and_seconds() {
        let recipe = Recipe::default();
        let steps: Vec<_> = recipe
            .steps()
            .iter()
            .map(|s| (s.start, s.end, s.target_ml.round()))
            .collect();
        assert_eq!(
            steps,
            [
                (0.0, 45.0, 40.0),
                (45.0, 105.0, 180.0),
                (105.0, 150.0, 300.0)
            ]
        );
        assert_eq!(recipe.duration(), Duration::from_secs(150));
        assert!(recipe.is_brewable());
    }

    #[test]
    fn poured_water_hits_each_target_at_the_end_of_its_step() {
        let recipe = Recipe::default();
        for step in recipe.steps() {
            assert!((recipe.poured_ml(step.end) - step.target_ml).abs() < 0.01);
        }
        assert_eq!(recipe.poured_ml(0.0), 0.0);
        assert!((recipe.poured_ml(999.0) - 300.0).abs() < 0.01);
    }

    #[test]
    fn rejects_pours_that_do_not_add_up() {
        let with_shares = |shares: &[f32]| Recipe {
            pours: shares
                .iter()
                .map(|&share| Pour { share, secs: 30.0 })
                .collect(),
            ..Recipe::default()
        };
        assert!(with_shares(&[0.4, 0.7, 1.0]).is_brewable());
        assert!(!with_shares(&[0.6, 0.6, 1.0]).is_brewable());
        assert!(!with_shares(&[0.5, 0.9]).is_brewable());
        assert!(!with_shares(&[0.1, 1.0]).is_brewable());
        assert!(!with_shares(&[]).is_brewable());
    }
}
