//! Fewer births as more children live and more parents read (Python's
//! `PlanningConfig`).
//!
//! Couples of 1300 took the children who came: births stopped when the
//! mother grew too old or one of the two died. Families grew smaller only
//! once couples thought it was theirs to choose, had reason to, and knew
//! how. So in each place a share of the couples plan (see `who_plan`): they
//! stop once as many of their children live as they want, and try again if
//! one dies. Nobody counts deaths: where more children live, births fall
//! because the children at home are alive.

use crate::config::{Config, PlanningConfig};
use crate::population::Population;

/// Children at home are counted by bands of this many years of age.
const BAND: i32 = 5;
const BANDS: usize = 6;
/// A child is this much younger than its mother, or more.
const YOUNGEST_MOTHER: i32 = 15;

/// The share of each place's couples who plan: those who read, as far as
/// their place is open to new ways.
pub fn who_plan(literacy: &[f64], openness: &[f64], cfg: &PlanningConfig) -> Vec<f64> {
    literacy.iter().zip(openness).map(|(l, o)| (cfg.most * l * o).clamp(0.0, 1.0)).collect()
}

/// The chance of a birth left to a couple who plan, against one who don't,
/// with this many `children` living and the mother this old. The number
/// wanted is a mean: with 2.5 half of them stop at two, the rest at three.
pub fn still_wanting(children: f64, age: i64, cfg: &PlanningConfig) -> f64 {
    let enough =
        if children >= 1.0 && age >= cfg.done_by { 1.0 } else { (children + 1.0 - cfg.wanted).clamp(0.0, 1.0) };
    1.0 - enough * (1.0 - cfg.slip)
}

/// How couples' plans bear on births this month.
pub struct Plans<'a> {
    share: Vec<f64>,
    /// The unmarried in each family, by age.
    at_home: Vec<[u16; BANDS]>,
    cfg: &'a PlanningConfig,
}

impl Plans<'_> {
    /// The plans of the `population`'s `families`, where `share` of each
    /// place's couples plan.
    pub fn new<'a>(population: &Population, families: usize, share: Vec<f64>, config: &'a Config) -> Plans<'a> {
        let mut at_home = vec![[0u16; BANDS]; families];
        for i in 0..population.len() {
            let band = (population.age_months[i] / (12 * BAND)) as usize;
            if band < BANDS && !population.married[i] {
                let here = &mut at_home[population.household[i] as usize][band];
                *here = here.saturating_add(population.count[i] as u16);
            }
        }
        Plans { share, at_home, cfg: &config.planning }
    }

    /// The living children at home of a woman of this `age` in `family`:
    /// its unmarried members young enough to be hers, to the nearest band.
    pub fn children(&self, family: usize, age: i64) -> f64 {
        let bands = ((age as i32 - YOUNGEST_MOTHER + BAND / 2) / BAND).clamp(0, BANDS as i32) as usize;
        self.at_home[family][..bands].iter().map(|&c| c as f64).sum()
    }

    /// Her chance of a birth against that of a couple who don't plan.
    pub fn chance(&self, family: usize, place: usize, age: i64) -> f64 {
        1.0 - self.share[place] * (1.0 - still_wanting(self.children(family, age), age, self.cfg))
    }
}
