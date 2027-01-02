//! One settlement: its land, its homes, what else stands there, and how they
//! change from quarter to quarter.

use crate::building::{Building, BUILDINGS};
use crate::chronicle::{Event, What};
use crate::council::Council;
use crate::industry::{Industry, INDUSTRIES};
use crate::kind::Kind;
use crate::land::Site;
use crate::order::Order;
use crate::payments::{Dues, Flows, For};
use crate::services::Services;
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

/// What people pay for in common.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Purse {
    /// Farthings.
    pub coins: i64,
    /// The share of all pay that is levied, settled once a year; and what it is
    /// held at, if it is (for a trial).
    pub levy: f32,
    pub held: Option<f32>,
    /// Farthings raised and spent since the start. (What was in it at the
    /// founding counts as raised.)
    pub raised: i64,
    pub spent: i64,
    /// What all here were paid before the levy, and what a craftsman was paid,
    /// in a quarter of the last year.
    pub paid: f32,
    pub wage: f32,
    /// Workers' quarters it paid for in the last quarter, on upkeep and on what
    /// is new.
    pub upkeep: f32,
    pub works: f32,
    /// The same for the guards, and for what those who have a say spend on
    /// themselves.
    pub guards: f32,
    pub court: f32,
    /// Farthings it spent on fees, the granary and the hungry.
    pub services: f32,
}

impl Purse {
    pub(crate) fn raise(&mut self, coins: i64) {
        self.coins += coins;
        self.raised += coins;
    }

    pub(crate) fn spend(&mut self, coins: i64) {
        self.coins -= coins;
        self.spent += coins;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settlement {
    pub kind: Kind,
    /// As the last quarter ended.
    pub people: u32,

    // --- Land ---
    pub site: Site,
    /// How many people its fields, its sheep, the sea and its woods give a
    /// usual living.
    pub fields: f32,
    pub sheep: f32,
    pub fishing: f32,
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

    // --- Who runs it ---
    pub purse: Purse,
    pub council: Council,
    pub order: Order,
    pub services: Services,
    pub chronicle: Vec<Event>,
    /// What is paid to single homes this quarter or taken from them, and what
    /// has been since the start.
    pub dues: Dues,
    pub flows: Flows,

    // --- Whom it lives off, looked at once a year ---
    /// How far its market is, in steps on the map.
    pub to_market: f32,
    /// The people whose market it is, and those who look to it as their city.
    pub market_people: f32,
    pub city_people: f32,
    /// The work there is here in what is made for the whole country.
    pub jobs: [f32; INDUSTRIES],
    /// The one that gives it a good part of its living, if one does.
    pub known_for: Option<Industry>,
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
    pub(crate) fn found(place: &Place, site: Site, luck: [f32; 2], s: &Settings) -> Settlement {
        let grown = place.workers.iter().sum::<u32>() as f32;
        let land = |share: f32, luck: f32| share * grown.min(s.fields_most) * (1.0 + s.uneven * (2.0 * luck - 1.0));
        let people = place.people.len() as u32;
        let country = &s.country[site.terrain as usize];
        let mut new = Settlement {
            kind: Kind::ALL.into_iter().rev().find(|&kind| people >= s.people_from[kind as usize]).unwrap_or_default(),
            people,
            site,
            fields: land(country.fields, luck[0]),
            sheep: land(country.sheep, luck[0]),
            fishing: land(country.fishing, luck[0]),
            woods: land(country.woods, luck[1]),
            homes: place.households,
            lived_in: place.households,
            market_wanted: place.town,
            ..Settlement::default()
        };
        new.stands = Building::ALL.map(|what| new.needed(what, s));
        new
    }

    /// Fills the purse as it might be found, once all that stands is known.
    pub(crate) fn found_purse(&mut self, place: &Place, usual: &Conditions, s: &Settings) {
        let paid = place.workers.iter().zip(usual.pay).map(|(&n, pay)| n as f32 * pay).sum();
        self.purse = Purse { paid, wage: usual.pay[CRAFTS], held: s.levy_held, ..Purse::default() };
        self.purse.raise((s.reserve * self.upkeep(s) * self.purse.wage) as i64);
        self.settle_levy(s);
    }

    /// Whether people from elsewhere come here to trade.
    pub fn has_market(&self) -> bool {
        self.stands[Building::MarketPlace as usize] >= 0.5
    }

    /// Homes there are plots for.
    pub fn plots(&self, s: &Settings) -> f32 {
        s.plots_by_the_road + self.stands[Building::Street as usize] * s.plan(Building::Street).serves
    }

    /// Plots there should be for new homes.
    fn spare_plots(&self, s: &Settings) -> f32 {
        self.lived_in as f32 * s.spare_plots + 2.0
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
                let plots = self.lived_in as f32 + self.spare_plots(s);
                ((plots - s.plots_by_the_road) / plan.serves).ceil().max(0.0)
            }
            Building::MarketPlace => self.market_wanted as u32 as f32,
            Building::Road => (!self.market_wanted && self.to_market > 0.0) as u32 as f32,
            _ => (self.people as f32 / plan.serves).ceil(),
        }
    }

    /// How many of them the purse is to have: those the council agrees to, if
    /// there is one, beside what owners have. What is left to owners it only
    /// keeps up until somebody buys it.
    fn wanted(&self, what: Building, s: &Settings) -> f32 {
        let (b, needed) = (what as usize, self.needed(what, s));
        if self.services.left_to_owners[b] {
            // (held private, it has nothing to do with it)
            if self.services.held.is_some() {
                0.0
            } else {
                needed.min(self.public(what))
            }
        } else if self.council.sits() && self.council.wants[b] <= 0.0 {
            0.0
        } else {
            (needed - self.services.private[b]).max(0.0)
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
        livings[FARMING] = self.fields + self.sheep + self.fishing;
        livings[WOODCUTTING] = self.woods;
        livings[CRAFTS] = self.people as f32 / s.home_custom
            + self.market_people / s.market_custom
            + self.city_people / s.city_custom
            + self.jobs.iter().sum::<f32>()
            + self.purse.upkeep
            + self.purse.works
            + self.services.works
            + (self.purse.guards + self.purse.court) * s.governing.made_here;
        livings[HEALING] = (grown * s.healers).min(houses(Building::HealersHouse));
        livings[TEACHING] = (grown * s.teachers).min(houses(Building::School));
        livings
    }

    /// How many work in each industry, if craftsmen are spread evenly over what
    /// there is to do.
    pub fn work_in(&self, craftsmen: u32, s: &Settings) -> [f32; INDUSTRIES] {
        let all = self.livings(0.0, s)[CRAFTS].max(1.0);
        self.jobs.map(|jobs| jobs * craftsmen as f32 / all)
    }

    /// The industry it has most work in, if that is a good part of all it lives
    /// off.
    fn main_industry(&self, grown: f32, s: &Settings) -> Option<Industry> {
        let jobs = |which: Industry| self.jobs[which as usize];
        let most = Industry::ALL.into_iter().max_by(|&a, &b| jobs(a).total_cmp(&jobs(b)))?;
        let good_part = s.known_from * self.livings(grown, s).iter().sum::<f32>();
        (jobs(most) > 0.0 && jobs(most) >= good_part).then_some(most)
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
    /// `usual` in the country, but for what it offers them (`serve`).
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

        let from_afar = 1.0 + s.food_from_afar * self.doublings(s).max(0.0);
        let road = 1.0 - s.road_helps * self.stands[Building::Road as usize].min(1.0);
        let goods = 1.0 + s.goods_from_afar * self.to_market * road;
        let whole = |price: u32, times: f32| (price as f32 * times).round() as u32;

        let mut openings: [u32; TRADES] = std::array::from_fn(|t| {
            ((livings[t] + 0.5) as u32).saturating_sub(place.workers[t] + place.apprentices[t])
        });
        // (one can always work on the land, for less the more do)
        openings[FARMING] = grown as u32;
        let (crime_brings, crime_risk) = self.robbing(place, &s.policing);
        let patients = s.patients * (1.0 + s.hospital_patients * self.share(Building::Hospital, s));
        Conditions {
            pay,
            levy: self.purse.levy,
            food_price: whole(usual.food_price, from_afar),
            goods_price: whole(usual.goods_price, goods),
            illness: usual.illness * self.illness(s),
            danger: (usual.danger + self.order.coming).min(1.0),
            crime_brings,
            crime_risk,
            killed: self.order.to_hang.clone(),
            payments: self.dues.list.iter().map(|due| due.0).collect(),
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

    /// A quarter has been lived under these `conditions`: homes were built and
    /// fell down, the levy was raised and spent, and it may have become
    /// something else.
    pub(crate) fn go_on(
        &mut self,
        place: &Place,
        conditions: &Conditions,
        answer: &Answer,
        quarter: i32,
        s: &Settings,
    ) {
        let (kind, known_for, stood) = (self.kind, self.known_for, self.stands);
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

        if !self.site.deposits.is_empty() {
            let work = self.work_in(place.workers[CRAFTS], s);
            self.site.deposits.iter_mut().for_each(|d| d.dug += work[d.industry as usize]);
        }
        self.known_for = self.main_industry(grown, s);

        self.settle_dues(place, answer, quarter, s);
        self.take_in(answer.levied, answer.earned + answer.levied, conditions.pay[CRAFTS], s);
        self.settle_services(conditions, answer, quarter, s);
        self.build(grown * s.hands + craftsmen * s.craftsmen_for_hire, s);
        self.judge(s);

        if self.kind != kind {
            self.tell(quarter, What::Became { kind: self.kind, rose: self.kind > kind });
        }
        if let Some(industry) = self.known_for.filter(|_| known_for.is_none()) {
            self.tell(quarter, What::KnownFor(industry));
        }
        for what in Building::ALL.into_iter().filter(|&what| stood[what as usize] < 0.5) {
            if self.stands[what as usize] >= 0.5 && what > Building::Well {
                self.tell(quarter, What::Built(what));
            }
        }
    }

    /// The quarter's payments have been made, or not in full.
    fn settle_dues(&mut self, place: &Place, answer: &Answer, quarter: i32, s: &Settings) {
        let before = self.flows;
        for (payment, what_for, made) in self.dues.settled(answer) {
            let person = payment.person;
            let part_paid = |part: f32| part * made as f32 / payment.coins as f32;
            match what_for {
                For::Taken { by } => {
                    self.flows.stolen -= made;
                    self.dues.give(by, -made, For::Loot);
                }
                For::Loot => self.flows.looted += made,
                For::Fine => self.flows.fined -= made,
                For::Earnings => {
                    self.flows.earned += made;
                    if made == 0 {
                        self.inherits(place, person);
                    }
                }
                For::Builds { what, part } => {
                    self.flows.built -= made;
                    self.stands[what as usize] += part_paid(part);
                    self.services.works += -made as f32 / self.purse.wage.max(1.0);
                    self.comes_by(place, person, what, part_paid(part), quarter);
                }
                For::Buys { what, part } => {
                    self.flows.bought -= made;
                    self.comes_by(place, person, what, part_paid(part), quarter);
                }
            }
        }
        let (fined, bought) = (self.flows.fined - before.fined, self.flows.bought - before.bought);
        self.purse.raise(fined + bought);
        self.reckon_crime(self.flows.stolen - before.stolen, fined, s);
    }

    /// The purse takes in what was `levied` of all that people were `paid`,
    /// when a craftsman's pay was `wage`.
    fn take_in(&mut self, levied: i64, paid: i64, wage: f32, s: &Settings) {
        let purse = &mut self.purse;
        purse.raise(levied);
        purse.paid += (paid as f32 - purse.paid) * s.remembers;
        purse.wage += (wage - purse.wage) * s.remembers;
    }

    /// Workers' quarters it takes each quarter to keep up what is needed.
    pub fn upkeep(&self, s: &Settings) -> f32 {
        let of = |what: Building| self.public(what).min(self.wanted(what, s)) * s.plan(what).cost;
        Building::ALL.map(of).iter().sum::<f32>() * s.wear
    }

    /// Workers' quarters it would take to build all that is lacking.
    pub fn lacking(&self, s: &Settings) -> f32 {
        let of = |what: Building| (self.wanted(what, s) - self.public(what)).max(0.0) * s.plan(what).cost;
        Building::ALL.map(of).iter().sum::<f32>()
    }

    /// Once a year: the levy is what upkeep takes, and enough to have what is
    /// lacking in some years, with something in reserve; and no more. (Where
    /// there is no council to settle it.)
    pub(crate) fn settle_levy(&mut self, s: &Settings) {
        let (upkeep, lacking) = (self.upkeep(s), self.lacking(s));
        let purse = &mut self.purse;
        let short = s.reserve * upkeep * purse.wage - purse.coins as f32;
        let wanted = (upkeep + lacking / s.catches_up) * purse.wage + short / 4.0;
        let levy = if purse.paid > 0.0 { wanted / purse.paid } else { 0.0 };
        purse.levy = purse.held.unwrap_or(levy.clamp(0.0, s.levy_most));
    }

    /// The purse pays for upkeep, then for guards and for those who have a say,
    /// and then for what is lacking most (to a council, what it wants most),
    /// one thing at a time, as far as its coins and the `hands` for hire go.
    /// What is no longer needed falls into ruin.
    fn build(&mut self, hands: f32, s: &Settings) {
        let wage = self.purse.wage.max(1.0);
        let affords = |coins: i64| (coins.max(0) as f32 / wage).min(hands);
        let needed = Building::ALL.map(|what| self.wanted(what, s) + self.services.private[what as usize]);
        let all = self.upkeep(s);
        let upkeep = all.min(affords(self.purse.coins));
        let kept_up = if all > 0.0 { upkeep / all } else { 1.0 };
        for b in 0..BUILDINGS {
            let (private, public) = (self.services.private[b], self.public(Building::ALL[b]));
            let worn = public - public.min(needed[b] - private) * kept_up;
            let public = public - worn * s.wear;
            // (nobody can tell a hundredth of a well)
            self.stands[b] = private + if public < 0.01 { 0.0 } else { public };
        }
        self.purse.spend(((upkeep * wage) as i64).min(self.purse.coins));
        let for_court = self.council.court * self.purse.paid;
        let mut pays = |coins: f32| {
            let coins = (coins as i64).min(self.purse.coins);
            self.purse.spend(coins);
            coins as f32 / wage
        };
        let guards = pays(self.council.guards as f32 * s.governing.guard_costs * wage);
        let court = pays(for_court);
        (self.purse.guards, self.purse.court) = (guards, court);

        // (Half of the reserve is kept for upkeep in bad times.)
        let spare = self.purse.coins - (0.5 * s.reserve * all * wage) as i64;
        let most = affords(spare).min(hands - upkeep).max(0.0);
        let mut time = most;
        while time > 0.0 {
            // (what is no longer needed is left unfinished)
            let on = self.work.filter(|w| needed[w.what as usize] > self.stands[w.what as usize]);
            let begin =
                |what: Building| Work { what, left: s.plan(what).cost * self.missing(what, needed[what as usize]) };
            let Some(mut work) = on.or_else(|| self.greatest_lack(s).map(begin)) else {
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
        self.purse.spend((((most - time) * wage) as i64).min(self.purse.coins));
        (self.purse.upkeep, self.purse.works) = (upkeep, most - time);
    }

    /// The share of what people need of a building that is missing. Of streets:
    /// of the plots there should be to spare.
    pub fn lack(&self, what: Building, s: &Settings) -> f32 {
        let needed = self.needed(what, s);
        if self.stands[what as usize] >= needed - 0.01 {
            return 0.0;
        }
        match what {
            Building::Street => {
                let spare = self.plots(s) - self.lived_in as f32;
                1.0 - (spare / self.spare_plots(s)).clamp(0.0, 1.0)
            }
            Building::MarketPlace | Building::Road => 1.0 - self.stands[what as usize],
            _ => 1.0 - self.share(what, s),
        }
    }

    /// (Of several as great, the first in the list.)
    fn greatest_lack(&self, s: &Settings) -> Option<Building> {
        let lacks = Building::ALL.map(|what| {
            let lack = self.lack(what, s);
            let wanted = self.council.wants[what as usize];
            let lack = if self.services.left_to_owners[what as usize] { 0.0 } else { lack };
            (what, if self.council.sits() { (lack > 0.0) as u32 as f32 * wanted } else { lack })
        });
        lacks.into_iter().filter(|(_, lack)| *lack > 0.0).reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|(w, _)| w)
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
        // (A village also has its green, and a city its great work, once those
        // can be built.)
        let has = |what: Building| self.share(what, s) >= s.enough;
        self.people as f32 >= s.people_from[kind as usize] as f32 * share
            && (kind < Kind::Hamlet || has(Building::Well))
            && (kind < Kind::Town || ((self.has_market() || self.known_for.is_some()) && has(Building::Drains)))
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

    /// Lives so many quarters in which people are paid `paid` farthings.
    fn levy_and_build(x: &mut Settlement, quarters: usize, paid: f32, s: &Settings) {
        for quarter in 0..quarters {
            if quarter % 4 == 0 {
                x.settle_levy(s);
            }
            x.take_in((paid * x.purse.levy) as i64, paid as i64, 200.0, s);
            x.build(20.0, s);
            assert_eq!(x.purse.coins, x.purse.raised - x.purse.spent);
            assert!(x.purse.coins >= 0 && (0.0..=s.levy_most).contains(&x.purse.levy));
        }
    }

    #[test]
    fn a_purse_builds_what_is_lacking_and_then_only_keeps_it_up() {
        let s = Settings::default();
        let mut x = bare(Kind::Village, 500);
        x.to_market = 2.0;
        let paid = 330.0 * 190.0;
        x.purse = Purse { paid, wage: 200.0, ..Purse::default() };
        levy_and_build(&mut x, 4, paid, &s);
        assert!(x.purse.levy > 0.02, "a levy of {} for all there is to build", x.purse.levy);
        levy_and_build(&mut x, 200, paid, &s);
        let needed = Building::ALL.map(|what| x.needed(what, &s));
        for what in Building::ALL {
            let b = what as usize;
            assert!((x.stands[b] - needed[b]).abs() < 0.02, "{}: {} of {}", what.name(), x.stands[b], needed[b]);
        }
        assert_eq!(x.purse.works, 0.0);
        let upkeep = x.upkeep(&s) * 200.0;
        assert!((x.purse.levy * paid / upkeep - 1.0).abs() < 0.05, "a levy of {} for {upkeep}", x.purse.levy);
        assert!((x.purse.coins as f32 / upkeep - s.reserve).abs() < 0.5, "{} in the purse", x.purse.coins);
    }

    #[test]
    fn what_is_lacking_most_is_built_first() {
        let s = Settings::default();
        let mut x = complete(Kind::Village, 1000, &s);
        x.stands[Building::Well as usize] *= 0.6;
        x.stands[Building::School as usize] *= 0.3;
        x.purse = Purse { wage: 200.0, ..Purse::default() };
        x.purse.raise(1_000_000);
        x.build(5.0, &s);
        assert_eq!(x.work.map(|w| w.what), Some(Building::School));
        // Upkeep comes before anything new, and hands are as scarce as coins.
        let upkeep = x.upkeep(&s);
        x.build(0.5 * upkeep, &s);
        assert_eq!(x.purse.works, 0.0);
        assert!(x.purse.upkeep <= 0.5 * upkeep * 1.0001);
    }

    #[test]
    fn what_is_not_kept_up_or_no_longer_needed_falls_into_ruin() {
        let s = Settings::default();
        let after = |people: u32, coins: i64| {
            let mut x = complete(Kind::Town, 2500, &s);
            let before = x.stands;
            (x.people, x.lived_in) = (people, people * 9 / 25);
            x.purse = Purse { wage: 200.0, ..Purse::default() };
            x.purse.raise(coins);
            (0..80).for_each(|_| x.build(1000.0, &s));
            [Building::Drains, Building::Well, Building::Hospital, Building::Street]
                .map(|what| x.stands[what as usize] / before[what as usize])
        };
        assert!(after(2500, 100_000_000).iter().all(|&share| share > 0.99));
        assert!(after(2500, 0).iter().all(|share| (0.3..0.45).contains(share)), "nobody pays for it");
        assert!(after(250, 100_000_000).iter().all(|share| (0.3..0.5).contains(share)), "few are left to use it");
    }

    #[test]
    fn a_place_is_known_for_what_gives_it_a_good_part_of_its_living() {
        let s = Settings::default();
        let known = |coal: f32, iron: f32| {
            let mut x = Settlement { fields: 100.0, ..complete(Kind::Village, 300, &s) };
            x.jobs[Industry::Coal as usize] = coal;
            x.jobs[Industry::Iron as usize] = iron;
            x.main_industry(200.0, &s)
        };
        assert_eq!(known(0.0, 0.0), None);
        assert_eq!(known(5.0, 0.0), None);
        assert_eq!(known(40.0, 20.0), Some(Industry::Coal));
        assert_eq!(known(20.0, 40.0), Some(Industry::Iron));
        assert_eq!(bare(Kind::Empty, 0).main_industry(0.0, &s), None);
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
