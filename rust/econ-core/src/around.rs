//! The country around a region: whom it can send.
//!
//! People come to a region from beyond it where a living is clearly better
//! than ordinary. They have to come from somewhere: most who moved to a
//! medieval town came from within a day's journey. So the country within
//! reach of the region's edge holds so many people, of whom only so many
//! set out in a year. Those who come are gone from it, those who leave the
//! region for the world beyond join it, and it fills again by its own
//! births only slowly. As it empties, those left in it have land to spare
//! and less reason to leave. A growing region thus draws much at first and
//! little later, and from then on has to grow by its own children.

use crate::config::Config;
use crate::geography::Geography;
use crate::grid::clip;

/// The country within reach of a region's edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Around {
    /// People living there now.
    pub people: f64,
    /// People its land feeds at the usual density.
    pub room: f64,
}

/// Square kilometres within `reach` of the edge of a region `wide` by
/// `high`, outside it (round at the corners).
fn ring(wide: f64, high: f64, reach: f64) -> f64 {
    2.0 * (wide + high) * reach + std::f64::consts::PI * reach * reach
}

impl Around {
    /// The country around a region with market towns, as thickly settled,
    /// and with as much land for each, as the region is at the start
    /// (`people` and `land` per place). `None`: nothing limits who comes.
    pub fn start(people: &[f64], land: &[f64], geo: &Geography, config: &Config) -> Option<Around> {
        if !config.around.enabled || !geo.has_towns() {
            return None;
        }
        let span = |at: &[f64]| {
            let (low, high) = at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
            high - low
        };
        let (wide, high) = (span(&geo.x), span(&geo.y));
        // (the places at the edge have fields beyond them: half the way to
        // the next place, on each side)
        let apart = wide.max(high).max(1.0) / (people.len() as f64).sqrt();
        let (wide, high) = (wide + apart, high + apart);
        let share = ring(wide, high, config.around.reach_km) / (wide * high);
        // (townsfolk live by their trades: a town holds as many as it has)
        let farmed: f64 = geo.usual_land(land).iter().sum::<f64>() * config.environment.people_per_plot;
        let townsfolk: f64 = (0..people.len()).filter(|&v| geo.town[v]).map(|v| people[v]).sum();
        Some(Around { people: share * people.iter().sum::<f64>(), room: share * (farmed + townsfolk) })
    }

    /// How good a living there is against an ordinary one, by the land to
    /// spare (as `migration::appeal` weighs a village's).
    pub fn appeal(&self, config: &Config) -> f64 {
        let (low, high) = config.migration.land_range;
        clip((self.room / self.people.max(1.0)).powf(1.0 - config.food.labor_share), low, high)
    }

    /// The most who would set out for the region in a month.
    pub fn most(&self, config: &Config) -> f64 {
        config.around.setting_out / 12.0 * self.people
    }

    /// A month goes by: `came` have gone to the region and `left` have come
    /// from it, and there are births where there is room for them.
    pub fn month(&mut self, came: f64, left: f64, config: &Config) {
        let spare = 1.0 - self.people / self.room.max(1.0);
        self.people = (self.people * (1.0 + config.around.refill / 12.0 * spare) + left - came).max(0.0);
    }
}

/// How many of the `wanted` come when at most `most` would set out: nearly
/// all while few are wanted, and never more than `most`.
pub fn who_come(wanted: f64, most: f64) -> f64 {
    if most <= 0.0 {
        0.0
    } else {
        most * (1.0 - (-wanted / most).exp())
    }
}
