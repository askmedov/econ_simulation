//! All the places, and time going on in them.

use crate::conditions::{Answer, Conditions};
use crate::lanes;
use crate::life::{self, Moment, Notes};
use crate::luck::Luck;
use crate::place::Place;
use crate::settings::{Settings, Tables};
use crate::totals::Totals;
use std::sync::Mutex;

/// Places a core takes at a time: few enough to share the work out evenly,
/// enough that cores seldom wait for each other.
const AT_A_TIME: usize = 16;

pub struct Country {
    pub places: Vec<Place>,
    /// What each place's people did last quarter.
    pub answers: Vec<Answer>,
    /// Quarters since the start.
    pub quarter: i32,
    /// How many cores to use, and whether to take eight people at a time.
    /// Neither changes any result.
    pub cores: usize,
    pub eight: bool,
    settings: Settings,
    tables: Tables,
    seed: u64,
    /// People, and farthings in all purses, as the last quarter ended.
    people: u64,
    coins: i64,
    /// The next number no person has had.
    next_id: u32,
}

impl Country {
    /// `people` numbered up to below `next_id`, already living in `places`.
    pub(crate) fn new(places: Vec<Place>, settings: Settings, seed: u64, next_id: u32, cores: usize) -> Country {
        let answers = vec![Answer::default(); places.len()];
        let tables = Tables::new(&settings);
        let eight = lanes::can_take_eight();
        let people = places.iter().map(|p| p.people.len() as u64).sum();
        let coins = places.iter().map(Place::coins).sum();
        Country {
            places,
            answers,
            quarter: 0,
            cores: cores.max(1),
            eight,
            settings,
            tables,
            seed,
            people,
            coins,
            next_id,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn people(&self) -> u64 {
        self.people
    }

    /// Farthings in all purses.
    pub fn coins(&self) -> i64 {
        self.coins
    }

    /// Lives one quarter, each place under its own `conditions`.
    ///
    /// A core takes a place from start to finish, so that its people are
    /// fetched from memory once. Panics if people or coins don't add up,
    /// which would be a mistake in the rules.
    pub fn live_a_quarter(&mut self, conditions: &[Conditions]) -> Totals {
        assert_eq!(conditions.len(), self.places.len(), "each place needs its conditions");
        assert!(self.quarter < i16::MAX as i32 - 200, "dates are kept in two bytes");
        self.set_ids_aside();
        let moment = Moment {
            settings: &self.settings,
            tables: &self.tables,
            luck: Luck::new(self.seed, self.quarter),
            quarter: self.quarter,
        };
        let eight = self.eight;

        let work = self.places.chunks_mut(AT_A_TIME).zip(conditions.chunks(AT_A_TIME));
        let work = Mutex::new(work.zip(self.answers.chunks_mut(AT_A_TIME)));
        let totals = Mutex::new(Totals::default());
        std::thread::scope(|scope| {
            for _ in 0..self.cores {
                scope.spawn(|| {
                    let (mut notes, mut mine) = (Notes::default(), Totals::default());
                    loop {
                        let next = work.lock().unwrap().next();
                        let Some(((places, conditions), answers)) = next else { break };
                        for ((place, conditions), answer) in places.iter_mut().zip(conditions).zip(answers) {
                            *answer = life::live_a_quarter(place, conditions, &moment, eight, &mut notes, &mut mine);
                        }
                    }
                    totals.lock().unwrap().add(&mine);
                });
            }
        });
        let totals = totals.into_inner().unwrap();
        assert_eq!(totals.people, self.people + totals.births - totals.deaths, "people add up");
        assert_eq!(
            totals.coins_held,
            self.coins + totals.earned - totals.spent - totals.unclaimed_coins,
            "coins add up"
        );
        (self.people, self.coins) = (totals.people, totals.coins_held);
        self.quarter += 1;
        totals
    }

    /// Makes sure each place has numbers for as many children as could be born
    /// in it this quarter. Done here, one place after another, so that who
    /// gets which number doesn't depend on which core is quicker.
    fn set_ids_aside(&mut self) {
        for place in &mut self.places {
            if (place.ids.len() as u32) < place.wives {
                // (enough for years: what is left of the last lot is lost)
                let lot = (place.wives * 2).max(16);
                let end = self.next_id.checked_add(lot).expect("fewer than four billion people have ever lived");
                place.ids = self.next_id..end;
                self.next_id = end;
            }
        }
    }
}
