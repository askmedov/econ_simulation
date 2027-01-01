//! Sums over people, for the report and the checks. Whole numbers only, so
//! that they come out the same whoever adds them up, in whatever order.

use crate::conditions::Answer;
use crate::person::{COARSE, FINE};
use crate::settings::OLDEST;

#[derive(Clone, Debug, PartialEq)]
pub struct Totals {
    /// As the quarter ends.
    pub people: u64,
    pub births: u64,
    pub deaths: u64,
    pub deaths_by_age: [u64; OLDEST + 1],
    /// Those who fell ill, and those who got less than nine tenths of the
    /// food they need.
    pub ill: u64,
    pub hungry: u64,
    /// Those who saw a healer, and those who changed trade.
    pub saw_healer: u64,
    pub changed_trade: u64,
    /// Children apprenticed, and people at school.
    pub apprenticed: u64,
    pub pupils: u64,
    /// Those who moved to another place.
    pub moved: u64,
    /// Couples who married.
    pub weddings: u64,
    /// Farthings and food (thousandths of a grown person's quarter).
    /// What they earned is after the levy.
    pub earned: i64,
    pub levied: i64,
    pub given: i64,
    pub taken: i64,
    pub spent: i64,
    pub unclaimed_coins: i64,
    pub coins_held: i64,
    pub food_held: u64,
    pub relief_used: u64,
    /// Those who robbed others.
    pub robbers: u64,
    /// Grown people as the quarter went, and sums over them.
    pub grown: u64,
    pub(crate) health: u64,
    pub(crate) satisfaction: u64,
    pub(crate) provided: u64,
    pub(crate) security: u64,
    pub(crate) family: u64,
    pub(crate) standing: u64,
    pub(crate) rests: u64,
    pub(crate) grievance: u64,
}

impl Default for Totals {
    fn default() -> Totals {
        Totals {
            people: 0,
            births: 0,
            deaths: 0,
            deaths_by_age: [0; OLDEST + 1],
            ill: 0,
            hungry: 0,
            saw_healer: 0,
            changed_trade: 0,
            apprenticed: 0,
            pupils: 0,
            moved: 0,
            weddings: 0,
            earned: 0,
            levied: 0,
            given: 0,
            taken: 0,
            spent: 0,
            unclaimed_coins: 0,
            coins_held: 0,
            food_held: 0,
            relief_used: 0,
            robbers: 0,
            grown: 0,
            health: 0,
            satisfaction: 0,
            provided: 0,
            security: 0,
            family: 0,
            standing: 0,
            rests: 0,
            grievance: 0,
        }
    }
}

impl Totals {
    /// Adds what one place's people did.
    pub(crate) fn count(&mut self, answer: &Answer) {
        self.births += answer.births as u64;
        self.deaths += answer.deaths as u64;
        self.earned += answer.earned;
        self.levied += answer.levied;
        self.given += answer.given;
        self.taken += answer.taken;
        self.relief_used += answer.relief_used;
        self.robbers += answer.robbers.len() as u64;
        self.moved += answer.came as u64;
        self.weddings += answer.weddings as u64;
        self.saw_healer += answer.saw_healer as u64;
        self.changed_trade += answer.got_in.iter().sum::<u32>() as u64;
        self.apprenticed += answer.apprenticed.iter().sum::<u32>() as u64;
        self.pupils += answer.pupils as u64;
        self.spent += answer.spent();
        self.unclaimed_coins += answer.unclaimed_coins;
    }

    pub(crate) fn add(&mut self, other: &Totals) {
        self.people += other.people;
        self.births += other.births;
        self.deaths += other.deaths;
        for (mine, theirs) in self.deaths_by_age.iter_mut().zip(&other.deaths_by_age) {
            *mine += theirs;
        }
        self.ill += other.ill;
        self.hungry += other.hungry;
        self.saw_healer += other.saw_healer;
        self.changed_trade += other.changed_trade;
        self.apprenticed += other.apprenticed;
        self.pupils += other.pupils;
        self.moved += other.moved;
        self.weddings += other.weddings;
        self.earned += other.earned;
        self.levied += other.levied;
        self.given += other.given;
        self.taken += other.taken;
        self.relief_used += other.relief_used;
        self.robbers += other.robbers;
        self.spent += other.spent;
        self.unclaimed_coins += other.unclaimed_coins;
        self.coins_held += other.coins_held;
        self.food_held += other.food_held;
        self.grown += other.grown;
        self.health += other.health;
        self.satisfaction += other.satisfaction;
        self.provided += other.provided;
        self.security += other.security;
        self.family += other.family;
        self.standing += other.standing;
        self.rests += other.rests;
        self.grievance += other.grievance;
    }

    fn a_grown_person(&self, sum: u64, whole: f32) -> f64 {
        sum as f64 / self.grown.max(1) as f64 / whole as f64
    }

    // Averages over grown people, from 0 to 1.
    pub fn average_satisfaction(&self) -> f64 {
        self.a_grown_person(self.satisfaction, FINE)
    }
    pub fn average_health(&self) -> f64 {
        self.a_grown_person(self.health, FINE)
    }
    pub fn average_provided(&self) -> f64 {
        self.a_grown_person(self.provided, COARSE)
    }
    pub fn average_security(&self) -> f64 {
        self.a_grown_person(self.security, COARSE)
    }
    pub fn average_family(&self) -> f64 {
        self.a_grown_person(self.family, COARSE)
    }
    pub fn average_standing(&self) -> f64 {
        self.a_grown_person(self.standing, COARSE)
    }
    /// The share of their days they rest.
    pub fn average_rest(&self) -> f64 {
        self.a_grown_person(self.rests, COARSE)
    }
    pub fn average_grievance(&self) -> f64 {
        self.a_grown_person(self.grievance, COARSE)
    }
}
