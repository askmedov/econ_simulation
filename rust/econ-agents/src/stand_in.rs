//! A stand-in for the economy around the people: it hands in the same numbers
//! each quarter, whatever they do. It has no market in it.

use crate::conditions::Conditions;
use crate::country::Country;
use crate::founding::Founding;
use crate::person::{HEALING, TRADES};
use crate::place::Place;

#[derive(Clone, Debug)]
pub struct StandIn {
    /// Prices, pay and illness, the same in every place.
    pub usual: Conditions,
    /// The share of a place's grown people each trade has work for. A trade
    /// has openings while it has fewer.
    pub jobs: [f32; TRADES],
    /// How many a healer has time for in a quarter. (With the usual fee it
    /// makes a healer's pay.)
    pub patients_a_healer: f32,
}

impl Default for StandIn {
    /// Work for as many in each trade as there are at the founding, and a
    /// little more; on the land for everybody.
    fn default() -> StandIn {
        let mut jobs = Founding::default().trades.map(|share| share * 1.05);
        jobs[0] = 1.0;
        StandIn { usual: Conditions::default(), jobs, patients_a_healer: 15.0 }
    }
}

impl StandIn {
    /// What to hand in for `place` this quarter.
    pub fn conditions(&self, place: &Place) -> Conditions {
        let grown = place.workers.iter().sum::<u32>() as f32;
        Conditions {
            openings: std::array::from_fn(|t| ((self.jobs[t] * grown + 0.5) as u32).saturating_sub(place.workers[t])),
            healer_room: (place.workers[HEALING] as f32 * self.patients_a_healer) as u32,
            ..self.usual.clone()
        }
    }

    /// The same for every place of a country.
    pub fn for_all(&self, country: &Country) -> Vec<Conditions> {
        country.places.iter().map(|place| self.conditions(place)).collect()
    }
}
