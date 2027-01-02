//! All the places, and time going on in them.

use crate::conditions::{Answer, Conditions};
use crate::decide::Around;
use crate::lanes;
use crate::life::{self, Moment, Notes};
use crate::luck::Luck;
use crate::moving::{self, Map, View};
use crate::place::Place;
use crate::prospects::Prospects;
use crate::settings::{Settings, Tables};
use crate::totals::Totals;
use std::sync::Mutex;

/// Places a core takes at a time: few enough to share the work out evenly,
/// enough that cores seldom wait for each other.
const AT_A_TIME: usize = 16;

#[derive(Clone)]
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
    map: Map,
    /// Every place as it was last quarter.
    views: Vec<View>,
    /// The next number no person has had.
    next_id: u32,
}

impl Country {
    /// `people` numbered up to below `next_id`, already living in `places`.
    pub(crate) fn new(places: Vec<Place>, settings: Settings, seed: u64, next_id: u32, cores: usize) -> Country {
        let answers = vec![Answer::default(); places.len()];
        let tables = Tables::new(&settings);
        let places_count = places.len();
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
            map: Map::even(places_count),
            views: Vec::new(),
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

    pub(crate) fn map(&self) -> &Map {
        &self.map
    }

    /// Says where each place lies (east and south), before the first quarter.
    /// Unless told, they lie on a square, each a step from the next. A journey
    /// is paid by the step.
    pub fn lay_out(&mut self, at: Vec<(f32, f32)>) {
        assert_eq!(at.len(), self.places.len(), "each place lies somewhere");
        assert!(self.views.is_empty(), "people have heard already where places lie");
        self.map = Map::new(at);
    }

    /// Adds a place with nobody in it yet, and gives its number. Those around
    /// hear of it at once, and come if it is worth it to them, under the
    /// `conditions` it begins with.
    pub fn add_place(&mut self, at: (f32, f32), conditions: &Conditions) -> usize {
        let pay = conditions.take_home();
        let place = Place { told_pay: pay, pay, ..Place::default() };
        let view = View::of(&place, conditions, &self.settings);
        self.places.push(place);
        self.answers.push(Answer::default());
        self.map.add(at);
        // (before the first quarter nobody has heard of anywhere)
        if !self.views.is_empty() {
            self.views.push(view);
            let luck = Luck::new(self.seed, self.quarter);
            moving::tell_of_the_new(&mut self.places, &self.views, &self.map, &luck);
        }
        self.places.len() - 1
    }

    /// Lives one quarter, each place under its own `conditions`.
    ///
    /// A core takes a place from start to finish, so that its people are
    /// fetched from memory once. Panics if people or coins don't add up,
    /// which would be a mistake in the rules.
    pub fn live_a_quarter(&mut self, conditions: &[Conditions]) -> Totals {
        assert_eq!(conditions.len(), self.places.len(), "each place needs its conditions");
        assert!(conditions.iter().all(|c| (0.0..=1.0).contains(&c.levy)), "a levy is a share of pay");
        let some = |x: f32| x.is_finite() && x >= 0.0;
        assert!(conditions.iter().all(|c| some(c.rest_gives) && some(c.comfort)), "rest and comfort are 0 or more");
        assert!(conditions.iter().all(|c| some(c.crime_risk)), "a risk is 0 or more");
        assert!(self.quarter < i16::MAX as i32 - 200, "dates are kept in two bytes");
        self.set_ids_aside();
        let moment = Moment {
            settings: &self.settings,
            tables: &self.tables,
            luck: Luck::new(self.seed, self.quarter),
            quarter: self.quarter,
        };
        if self.views.is_empty() {
            // (nobody has heard of any place yet: they learn how each is now)
            self.views = views(&self.places, conditions, &self.settings);
            moving::acquaint(&mut self.places, &self.views, &self.map, &moment.luck);
        }

        let (eight, map, seen) = (self.eight, &self.map, &self.views[..]);
        let totals = share_out(
            &mut self.places,
            conditions,
            &mut self.answers,
            self.cores,
            |number, place, conditions, answer, notes, totals| {
                let around = Around { number, map, views: seen };
                *answer = life::live_a_quarter(place, conditions, &around, &moment, eight, notes, totals);
            },
        );
        moving::promise_homes(&mut self.places, conditions, &self.answers, &moment);
        self.views = views(&self.places, conditions, &self.settings);
        assert_eq!(totals.people, self.people + totals.births - totals.deaths, "people add up");
        assert_eq!(
            totals.coins_held,
            self.coins + totals.earned + totals.given - totals.taken - totals.spent - totals.unclaimed_coins,
            "coins add up"
        );
        (self.people, self.coins) = (totals.people, totals.coins_held);
        self.quarter += 1;
        totals
    }

    /// What life in a place offers its people, whatever is done there (see
    /// `Prospects`).
    pub fn prospects(&self, place: usize) -> Prospects<'_> {
        let moment = Moment {
            settings: &self.settings,
            tables: &self.tables,
            luck: Luck::new(self.seed, self.quarter),
            quarter: self.quarter,
        };
        Prospects::of(&self.places[place], moment, self.eight)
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

/// How places look to people elsewhere.
fn views(places: &[Place], conditions: &[Conditions], s: &Settings) -> Vec<View> {
    places.iter().zip(conditions).map(|(place, conditions)| View::of(place, conditions, s)).collect()
}

/// Does `work` for every place, shared out among the cores: given the place's
/// number, what is handed in for it and its answer to fill in.
fn share_out<F>(
    places: &mut [Place],
    conditions: &[Conditions],
    answers: &mut [Answer],
    cores: usize,
    work: F,
) -> Totals
where
    F: Fn(usize, &mut Place, &Conditions, &mut Answer, &mut Notes, &mut Totals) + Sync,
{
    let lots = places.chunks_mut(AT_A_TIME).zip(conditions.chunks(AT_A_TIME)).zip(answers.chunks_mut(AT_A_TIME));
    let lots = Mutex::new(lots.enumerate());
    let totals = Mutex::new(Totals::default());
    std::thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(|| {
                let (mut notes, mut mine) = (Notes::default(), Totals::default());
                loop {
                    let next = lots.lock().unwrap().next();
                    let Some((lot, ((places, conditions), answers))) = next else { break };
                    for (i, ((place, conditions), answer)) in places.iter_mut().zip(conditions).zip(answers).enumerate()
                    {
                        work(lot * AT_A_TIME + i, place, conditions, answer, &mut notes, &mut mine);
                    }
                }
                totals.lock().unwrap().add(&mine);
            });
        }
    });
    totals.into_inner().unwrap()
}
