//! One settlement: its land, its homes, what else stands there, and how they
//! change from quarter to quarter.

use crate::building::{Building, BUILDINGS};
use crate::kind::Kind;
use crate::settings::Settings;
use econ_agents::person::{FARMING, HEALING, TEACHING, TRADES, WOODCUTTING};
use econ_agents::{Answer, Conditions, Place};

pub const CRAFTS: usize = 2;

/// Something being built, and the work still to be done, in workers' quarters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Work {
    pub what: Building,
    pub left: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settlement {
    pub kind: Kind,
    /// As the last quarter ended.
    pub people: u32,

    // --- Land ---
    /// How many farmers its fields, and how many woodcutters its woods, give a
    /// usual living.
    pub fields: f32,
    pub woods: f32,

    // --- What stands there ---
    /// Homes, lived in or empty, and how many of them are lived in.
    pub homes: u32,
    pub lived_in: u32,
    /// How many of each building. (Part of one where upkeep fell short.)
    pub stands: [f32; BUILDINGS],
    pub work: Option<Work>,
    /// Homes that could be put up in the time people have had for it, and
    /// empty ones that are about to fall down: the parts of a home left over.
    pub time_to_build: f32,
    pub falling: f32,
    /// The share of their days people gave to building and upkeep.
    pub common_work: f32,

    // --- Whom it lives off, looked at once a year ---
    /// How far its market is, in steps on the map.
    pub to_market: f32,
    /// The people whose market it is, and those who look to it as their city.
    pub market_people: f32,
    pub city_people: f32,
    /// Whether a market place here would draw enough people.
    pub market_wanted: bool,

    // --- What it is on the way to ---
    /// Quarters it has had what the next kind takes, and those it has lacked
    /// what its own does.
    pub rising: u8,
    pub sinking: u8,

    // --- Since the founding ---
    pub built: u32,
    pub fallen: u32,
}

impl Settlement {
    /// A settlement as it might be found, with what one of its size needs.
    pub(crate) fn found(place: &Place, luck: [f32; 2], s: &Settings) -> Settlement {
        let grown = place.workers.iter().sum::<u32>() as f32;
        let land = |share: f32, luck: f32| share * grown.min(s.fields_most) * (1.0 + s.uneven * (2.0 * luck - 1.0));
        let people = place.people.len() as u32;
        let mut new = Settlement {
            kind: Kind::ALL.into_iter().rev().find(|&kind| people >= s.people_from[kind as usize]).unwrap_or_default(),
            people,
            fields: land(s.fields, luck[0]),
            woods: land(s.woods, luck[1]),
            homes: place.households,
            lived_in: place.households,
            market_wanted: place.town,
            ..Settlement::default()
        };
        new.stands = Building::ALL.map(|what| new.needed(what, s));
        new
    }

    /// Whether people from elsewhere come here to trade.
    pub fn has_market(&self) -> bool {
        self.stands[Building::MarketPlace as usize] >= 0.5
    }

    /// Homes there are plots for.
    pub fn plots(&self, s: &Settings) -> f32 {
        s.plots_by_the_road + self.stands[Building::Street as usize] * s.plan(Building::Street).serves
    }

    /// How many of a building the people here would have use for.
    pub fn needed(&self, what: Building, s: &Settings) -> f32 {
        let plan = s.plan(what);
        // (what the next kind has to have may be built on the way to it)
        let on_the_way = self.kind.above().filter(|&next| self.people >= s.people_from[next as usize]);
        if self.kind == Kind::Empty || on_the_way.unwrap_or(self.kind) < plan.from {
            return 0.0;
        }
        match what {
            Building::Street => {
                ((self.lived_in as f32 * 1.05 + 2.0 - s.plots_by_the_road) / plan.serves).ceil().max(0.0)
            }
            Building::MarketPlace => self.market_wanted as u32 as f32,
            Building::Road => (!self.market_wanted && self.to_market > 0.0) as u32 as f32,
            _ => (self.people as f32 / plan.serves).ceil(),
        }
    }

    /// The share of what is needed of a building that stands, 0 to 1.
    pub fn share(&self, what: Building, s: &Settings) -> f32 {
        let enough_for = self.stands[what as usize] * s.plan(what).serves;
        (enough_for / self.people.max(1) as f32).min(1.0)
    }

    /// What there is to live off here: how many could make a usual living in
    /// each trade.
    pub fn livings(&self, grown: f32, s: &Settings) -> [f32; TRADES] {
        let houses = |what: Building| self.stands[what as usize] * s.work_a_house;
        let mut livings = [0.0; TRADES];
        livings[FARMING] = self.fields;
        livings[WOODCUTTING] = self.woods;
        livings[CRAFTS] = self.people as f32 / s.home_custom
            + self.market_people / s.market_custom
            + self.city_people / s.city_custom;
        livings[HEALING] = (grown * s.healers).min(houses(Building::HealersHouse));
        livings[TEACHING] = (grown * s.teachers).min(houses(Building::School));
        livings
    }

    /// How much illness is about, against the usual.
    pub fn illness(&self, s: &Settings) -> f32 {
        let crowded = 1.0 + s.crowding_ills * self.doublings(s);
        let helps = |what, help: f32| 1.0 - help * self.share(what, s);
        crowded.max(s.least_ill)
            * helps(Building::Well, s.wells_help)
            * helps(Building::Drains, s.drains_help)
            * helps(Building::Hospital, s.hospital_helps)
    }

    /// How often one must double an uncrowded place to come to its size.
    fn doublings(&self, s: &Settings) -> f32 {
        (self.people.max(1) as f32 / s.uncrowded).log2()
    }

    /// What is handed in for its people this quarter, when things are as
    /// `usual` in the country.
    pub fn conditions(&self, place: &Place, usual: &Conditions, s: &Settings) -> Conditions {
        let grown = place.workers.iter().sum::<u32>() as f32;
        let livings = self.livings(grown, s);
        // What a living is worth when more or fewer share it.
        let shared = |trade: usize, power: f32, most: f32| {
            (livings[trade] / place.workers[trade].max(1) as f32).powf(power).min(most)
        };
        let mut pay = usual.pay;
        pay[FARMING] *= shared(FARMING, s.crowded_land, s.land_most);
        pay[WOODCUTTING] *= shared(WOODCUTTING, s.crowded_land, s.land_most);
        pay[CRAFTS] *= shared(CRAFTS, s.shared_custom, s.custom_most);
        // (the days given to common work earn nothing)
        pay.iter_mut().for_each(|pay| *pay *= 1.0 - self.common_work);

        let from_afar = 1.0 + s.food_from_afar * self.doublings(s).max(0.0);
        let food = from_afar * (1.0 - s.mills_help * self.share(Building::Mill, s));
        let road = 1.0 - s.road_helps * self.stands[Building::Road as usize].min(1.0);
        let goods = 1.0 + s.goods_from_afar * self.to_market * road;
        let whole = |price: u32, times: f32| (price as f32 * times).round() as u32;

        let mut openings: [u32; TRADES] = std::array::from_fn(|t| {
            ((livings[t] + 0.5) as u32).saturating_sub(place.workers[t] + place.apprentices[t])
        });
        // (one can always work on the land, for less the more do)
        openings[FARMING] = grown as u32;
        let patients = s.patients * (1.0 + s.hospital_patients * self.share(Building::Hospital, s));
        Conditions {
            pay,
            food_price: whole(usual.food_price, food),
            goods_price: whole(usual.goods_price, goods),
            illness: usual.illness * self.illness(s),
            openings,
            homes: self.homes_to_be_had(s),
            healer_room: (place.workers[HEALING] as f32 * patients) as u32,
            school_room: (place.workers[TEACHING] as f32 * s.pupils) as u32,
            ..usual.clone()
        }
    }

    /// Homes for new couples and newcomers: those that stand empty, and those
    /// there is time and a plot to build.
    pub fn homes_to_be_had(&self, s: &Settings) -> u32 {
        let plots = (self.plots(s) as u32).saturating_sub(self.homes);
        self.homes - self.lived_in + (self.time_to_build as u32).min(plots)
    }

    /// A quarter has been lived: homes were built and fell down, neighbours saw
    /// to what is common, and it may have become something else.
    pub(crate) fn go_on(&mut self, place: &Place, answer: &Answer, s: &Settings) {
        self.people = place.people.len() as u32;
        // (Homes left in this quarter can be had from the next one on.)
        self.lived_in = place.households + answer.new_homes;
        let new = self.lived_in.saturating_sub(self.homes);
        self.homes += new;
        self.built += new;
        let craftsmen = place.workers[CRAFTS] as f32;
        let grown = place.workers.iter().sum::<u32>() as f32;
        let time = grown * s.raised_by_all + craftsmen * s.raised_by_craftsmen;
        // (what isn't used is lost, but for enough to begin the next one)
        self.time_to_build = ((self.time_to_build - new as f32).clamp(0.0, 1.0) + time).max(0.0);

        self.falling += (self.homes - self.lived_in) as f32 * s.empty_fall;
        let fall = (self.falling as u32).min(self.homes - self.lived_in);
        self.falling = if self.homes == self.lived_in { 0.0 } else { self.falling - fall as f32 };
        self.homes -= fall;
        self.fallen += fall;

        self.build(grown, s);
        self.judge(s);
    }

    /// Neighbours keep up what they need, and then build what they lack, one
    /// thing at a time. What they no longer need falls into ruin.
    fn build(&mut self, grown: f32, s: &Settings) {
        let most = grown * s.common_work;
        let needed = Building::ALL.map(|what| self.needed(what, s));
        let upkeep = |b: usize, stands: &[f32; BUILDINGS]| stands[b].min(needed[b]) * s.plans[b].cost * s.wear;
        let all: f32 = (0..BUILDINGS).map(|b| upkeep(b, &self.stands)).sum();
        let kept_up = if all > most { most / all } else { 1.0 };
        for b in 0..BUILDINGS {
            let worn = self.stands[b] - self.stands[b].min(needed[b]) * kept_up;
            self.stands[b] = (self.stands[b] - worn * s.wear).max(0.0);
            // (nobody can tell a hundredth of a well)
            if self.stands[b] < 0.01 {
                self.stands[b] = 0.0;
            }
        }
        let mut time = most - all * kept_up;
        while time > 0.0 {
            // (what is no longer needed is left unfinished)
            let on = self.work.filter(|w| needed[w.what as usize] > self.stands[w.what as usize]);
            let next = || Building::ALL.into_iter().find(|&w| self.lacks(w, needed[w as usize]));
            let begin =
                |what: Building| Work { what, left: s.plan(what).cost * self.missing(what, needed[what as usize]) };
            let Some(mut work) = on.or_else(|| next().map(begin)) else {
                self.work = None;
                break;
            };
            let done = time.min(work.left);
            work.left -= done;
            time -= done;
            self.work = Some(work);
            if work.left <= 0.0 {
                let b = work.what as usize;
                self.stands[b] += self.missing(work.what, needed[b]);
                self.work = None;
            }
        }
        self.common_work = if grown > 0.0 { (most - time) / grown } else { 0.0 };
    }

    fn lacks(&self, what: Building, needed: f32) -> bool {
        self.stands[what as usize] < needed - 0.01
    }

    /// The part of one building that is missing: all of it, or what upkeep left
    /// undone.
    fn missing(&self, what: Building, needed: f32) -> f32 {
        let stands = self.stands[what as usize];
        (stands.floor() + 1.0 - stands).min(needed - stands)
    }

    /// Whether it has the people and buildings a kind takes, if it takes
    /// `share` of the people.
    fn is_fit_for(&self, kind: Kind, share: f32, s: &Settings) -> bool {
        // (A village also has its church, and a city walls and a great work,
        // once those can be built.)
        let has = |what: Building| self.share(what, s) >= s.enough;
        self.people as f32 >= s.people_from[kind as usize] as f32 * share
            && (kind < Kind::Hamlet || has(Building::Well))
            && (kind < Kind::Town || (self.has_market() && has(Building::Drains)))
            && (kind < Kind::City || has(Building::Hospital))
    }

    /// A kind is earned by having what it takes for a year, and lost by lacking
    /// it for five. Only emptying and being settled again show at once.
    fn judge(&mut self, s: &Settings) {
        if (self.people == 0) != (self.kind == Kind::Empty) {
            self.kind = if self.people == 0 { Kind::Empty } else { Kind::RoadsideHouse };
            (self.rising, self.sinking) = (0, 0);
            return;
        }
        let next = self.kind.above().filter(|&next| self.kind != Kind::Empty && self.is_fit_for(next, 1.0, s));
        self.rising = if next.is_some() { self.rising + 1 } else { 0 };
        let falls_short = self.kind > Kind::RoadsideHouse && !self.is_fit_for(self.kind, s.lost_below, s);
        self.sinking = if falls_short { self.sinking + 1 } else { 0 };
        if self.rising >= s.earned_after {
            self.kind = next.expect("there is a next kind");
            (self.rising, self.sinking) = (0, 0);
        } else if self.sinking >= s.lost_after {
            self.kind = self.kind.below();
            (self.rising, self.sinking) = (0, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With homes enough and nothing else.
    fn bare(kind: Kind, people: u32) -> Settlement {
        let homes = people / 3 + 1;
        Settlement { kind, people, homes, lived_in: homes, ..Settlement::default() }
    }

    /// The same with all it needs.
    fn complete(kind: Kind, people: u32, s: &Settings) -> Settlement {
        let mut x = Settlement { market_wanted: kind >= Kind::Town, to_market: 3.0, ..bare(kind, people) };
        x.stands = Building::ALL.map(|what| x.needed(what, s));
        x
    }

    #[test]
    fn crowding_brings_illness_and_what_a_town_builds_takes_most_of_it_away() {
        let s = Settings::default();
        for (people, bare_ill, complete_ill) in [(500, 1.0, 0.9), (2500, 1.35, 0.87), (20_000, 1.8, 1.16)] {
            let kind = if people > 1500 { Kind::Town } else { Kind::Village };
            assert!((bare(kind, people).illness(&s) - bare_ill).abs() < 0.01, "{people} people");
            assert!((complete(kind, people, &s).illness(&s) - complete_ill).abs() < 0.01, "{people} people");
        }
        assert_eq!(bare(Kind::Hamlet, 40).illness(&s), s.least_ill);
    }

    #[test]
    fn a_kind_is_earned_in_a_year_and_only_with_its_buildings() {
        let s = Settings::default();
        let after = |mut x: Settlement, quarters: u8| {
            (0..quarters).for_each(|_| x.judge(&s));
            x.kind
        };
        let ready = Settlement { market_wanted: true, ..complete(Kind::Town, 2000, &s) };
        let ready = Settlement { kind: Kind::Village, ..ready };
        assert_eq!(after(ready.clone(), s.earned_after - 1), Kind::Village);
        assert_eq!(after(ready.clone(), s.earned_after), Kind::Town);
        for missing in [Building::MarketPlace, Building::Drains, Building::Well] {
            let mut x = ready.clone();
            x.stands[missing as usize] = 0.0;
            assert!(after(x, 19) <= Kind::Village, "without {}", missing.name());
        }
        let crowded = Settlement { kind: Kind::Village, ..complete(Kind::Village, 2000, &s) };
        assert_eq!(after(crowded, 100), Kind::Village, "many people alone don't make a town");
    }

    #[test]
    fn a_kind_is_lost_only_after_years_of_being_much_smaller() {
        let s = Settings::default();
        let after = |people: u32, quarters: u8| {
            let mut x = complete(Kind::Town, people, &s);
            (0..quarters).for_each(|_| x.judge(&s));
            x.kind
        };
        assert_eq!(after(1100, 200), Kind::Town, "it still has more than two thirds of a town's people");
        assert_eq!(after(900, s.lost_after - 1), Kind::Town);
        assert_eq!(after(900, s.lost_after), Kind::Village);
        let mut x = complete(Kind::Village, 0, &s);
        x.judge(&s);
        assert_eq!(x.kind, Kind::Empty);
        x.people = 3;
        x.judge(&s);
        assert_eq!(x.kind, Kind::RoadsideHouse, "somebody has settled there again");
    }

    #[test]
    fn neighbours_build_what_they_lack_and_keep_it_up() {
        let s = Settings::default();
        let mut x = bare(Kind::Village, 500);
        x.to_market = 2.0;
        let grown = 330.0;
        let mut worked = 0.0;
        for _ in 0..200 {
            x.build(grown, &s);
            assert!(x.common_work <= s.common_work * 1.0001);
            worked += x.common_work * grown;
        }
        let needed = Building::ALL.map(|what| x.needed(what, &s));
        for what in Building::ALL {
            let b = what as usize;
            assert!((x.stands[b] - needed[b]).abs() < 0.02, "{}: {} of {}", what.name(), x.stands[b], needed[b]);
        }
        let cost: f32 = (0..BUILDINGS).map(|b| needed[b] * s.plans[b].cost).sum();
        assert!(worked > cost, "{worked} quarters of work for what takes {cost}");
        // Once all of it stands, only the upkeep is left to do.
        assert!((x.common_work * grown - cost * s.wear).abs() < 0.05 * cost * s.wear);
    }

    #[test]
    fn what_nobody_keeps_up_falls_into_ruin() {
        let s = Settings::default();
        let mut x = complete(Kind::Town, 2500, &s);
        let before = x.stands;
        // (a tenth of the people are left, too few to keep up a town)
        x.people = 250;
        x.lived_in = 90;
        (0..80).for_each(|_| x.build(170.0, &s));
        for what in [Building::Drains, Building::Well, Building::Hospital, Building::Street] {
            let share = x.stands[what as usize] / before[what as usize];
            assert!((0.05..0.65).contains(&share), "{share} of the {}s stand", what.name());
        }
    }

    #[test]
    fn more_farmers_on_the_same_fields_earn_less_each_but_more_together() {
        let s = Settings::default();
        let usual = Conditions::default();
        let x = Settlement { fields: 100.0, ..complete(Kind::Village, 500, &s) };
        let pay = |farmers: u32| {
            let mut place = Place::default();
            place.workers[FARMING] = farmers;
            x.conditions(&place, &usual, &s).pay[FARMING]
        };
        assert_eq!(pay(100), usual.pay[FARMING]);
        assert!(pay(200) < 0.8 * pay(100));
        assert!(pay(200) * 200.0 > pay(100) * 100.0);
        assert_eq!(pay(1), s.land_most * usual.pay[FARMING], "one alone can't work it all");
    }

    #[test]
    fn homes_need_plots_and_time_to_build_and_empty_ones_can_be_had() {
        let s = Settings::default();
        let mut x = complete(Kind::Village, 600, &s);
        let plots = x.plots(&s) as u32 - x.homes;
        assert_eq!(x.homes_to_be_had(&s), 0);
        x.time_to_build = 2.5;
        assert_eq!(x.homes_to_be_had(&s), 2);
        x.time_to_build = 1000.0;
        assert_eq!(x.homes_to_be_had(&s), plots);
        x.lived_in -= 7;
        assert_eq!(x.homes_to_be_had(&s), plots + 7);
    }
}
