//! A stand-in for the economy around the people: it hands in the same numbers
//! each quarter, whatever they do. It has no market in it.

use crate::conditions::Conditions;
use crate::country::Country;
use crate::founding::Founding;
use crate::person::{HEALING, TEACHING, TRADES, WOODCUTTING};
use crate::place::Place;

#[derive(Clone, Debug)]
pub struct StandIn {
    /// Prices, pay and illness, before the differences below.
    pub usual: Conditions,
    /// How much better or worse land can be than usual, and with it pay in
    /// farming and woodcutting. (Each place's land stays as it is.)
    pub uneven: f32,
    /// How much more towns pay in the other trades, and how much dearer food
    /// is there.
    pub town_pay: f32,
    pub town_food: f32,
    /// A place has homes for this many times the households it was founded
    /// with, and takes in at most this share of its households a quarter.
    pub room: f32,
    pub takes_in: f32,
    /// The share of a place's grown people each trade has work for. A trade
    /// has openings while it has fewer.
    pub jobs: [f32; TRADES],
    /// How many a healer has time for in a quarter. (With the usual fee it
    /// makes a healer's pay.)
    pub patients_a_healer: f32,
    /// How many pupils a teacher has seats for.
    pub pupils_a_teacher: f32,
}

impl Default for StandIn {
    /// Work for as many in each trade as there are at the founding, and a
    /// little more; on the land for everybody.
    fn default() -> StandIn {
        let mut jobs = Founding::default().trades.map(|share| share * 1.05);
        jobs[0] = 1.0;
        StandIn {
            usual: Conditions::default(),
            uneven: 0.2,
            town_pay: 0.2,
            town_food: 0.1,
            room: 1.3,
            takes_in: 0.03,
            jobs,
            patients_a_healer: 15.0,
            pupils_a_teacher: 10.0,
        }
    }
}

impl StandIn {
    /// The same, but with every place alike and no homes to be had, so that
    /// nobody moves.
    pub fn alike() -> StandIn {
        StandIn { uneven: 0.0, town_pay: 0.0, town_food: 0.0, room: 0.0, ..StandIn::default() }
    }

    /// How good the land of a place is, against the usual.
    pub fn land(&self, number: usize) -> f32 {
        // (as good as a draw, and the same in every run)
        let mixed = (number as u32 + 1).wrapping_mul(0x9E37_79B1) >> 16;
        1.0 + self.uneven * (mixed as f32 / 32768.0 - 1.0)
    }

    /// What to hand in for `place`, the country's `number`th, this quarter.
    pub fn conditions(&self, number: usize, place: &Place) -> Conditions {
        let grown = place.workers.iter().sum::<u32>() as f32;
        let land = self.land(number);
        let (town_pay, town_food) = if place.town { (1.0 + self.town_pay, 1.0 + self.town_food) } else { (1.0, 1.0) };
        let homes = (place.founded_with as f32 * self.room) as u32;
        let takes_in = (place.households as f32 * self.takes_in).ceil() as u32;
        Conditions {
            pay: std::array::from_fn(|t| self.usual.pay[t] * if t <= WOODCUTTING { land } else { town_pay }),
            food_price: (self.usual.food_price as f32 * town_food).round() as u32,
            homes: homes.saturating_sub(place.households).min(takes_in),
            openings: std::array::from_fn(|t| {
                ((self.jobs[t] * grown + 0.5) as u32).saturating_sub(place.workers[t] + place.apprentices[t])
            }),
            healer_room: (place.workers[HEALING] as f32 * self.patients_a_healer) as u32,
            school_room: (place.workers[TEACHING] as f32 * self.pupils_a_teacher) as u32,
            ..self.usual.clone()
        }
    }

    /// The same for every place of a country.
    pub fn for_all(&self, country: &Country) -> Vec<Conditions> {
        country.places.iter().enumerate().map(|(number, place)| self.conditions(number, place)).collect()
    }
}
