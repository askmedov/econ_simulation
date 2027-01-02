//! What a place offers its people besides work and homes: who owns it, and who
//! pays for it.
//!
//! Some things nobody can be charged for (streets, drains, guards): the purse
//! sees to them, or nobody. For others one can ask a price: mills, healer's
//! houses and schools. The purse may have them, or anybody with the coins, who
//! then lives partly off what the others pay and leaves it to their children.
//! Of what a healer and a school ask, the purse may pay a part. It may also lay
//! in food for bad years, and feed those who can't buy any.
//!
//! Nobody is told which is better. Each on the council compares what a thing
//! costs them as a price with what it costs them as a levy. A levy goes by what
//! one earns, and a price doesn't, so those who earn much would rather pay the
//! price.

use crate::building::{Building, BUILDINGS};
use crate::chronicle::{What, Who};
use crate::council::{agreed, Seat};
use crate::payments::For;
use crate::settings::{Providing, Settings};
use crate::settlement::Settlement;
use econ_agents::person::{Person, NOBODY};
use econ_agents::{Answer, Conditions, Place};

/// What one can ask a price for.
pub const CHARGED: [Building; 3] = [Building::Mill, Building::HealersHouse, Building::School];

/// All of it is the purse's, and free, or none of it is. (For a trial.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Public,
    Private,
}

/// Somebody has a part of the buildings of one kind: 1 is a whole one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Owned {
    pub person: u32,
    /// Who they were married to when they came by it.
    spouse: u32,
    pub what: Building,
    pub part: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Services {
    /// What it is held to, if it is.
    pub held: Option<Held>,

    // --- Who has them ---
    /// What belongs to people of the place (the rest is the purse's), and how
    /// much of each building that is together.
    pub owned: Vec<Owned>,
    pub private: [f32; BUILDINGS],
    /// Whether the council leaves it to them to see to it.
    pub left_to_owners: [bool; BUILDINGS],
    /// The most they may ask, in times what keeps it up and brings the usual
    /// return.
    pub cap: f32,
    /// Workers' quarters that owners paid for in the last quarter.
    pub works: f32,

    // --- Who pays ---
    /// The shares of what a healer and a school ask that the purse pays.
    pub paid: [f32; 2],

    // --- Bad years ---
    /// Food in the granary, for so many grown people for a quarter; and how many
    /// quarters' food for everybody they would have there.
    pub store: f32,
    pub store_wanted: f32,
    /// The share of all pay they would give at most for the hungry.
    pub for_hungry: f32,
    /// What food usually costs, and how much dearer than that it has been, on
    /// average, as far as people remember.
    pub food_costs: f32,
    pub dear: f32,

    pub used: Used,
    pub terms: Terms,
}

/// What people used in a quarter lately.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Used {
    /// Food bought, for so many grown people.
    pub food: f32,
    /// How many were seen by a healer, and how many went to school.
    pub visits: f32,
    pub pupils: f32,
    /// Farthings for food for the hungry.
    pub relief: f32,
}

/// On what terms a quarter is lived.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Terms {
    /// The farthings that go to owners: of what food for a grown person costs,
    /// of what a healer asks, and of what a school does (as `CHARGED`).
    pub tolls: [f32; 3],
    /// What a healer and a school ask, and what the purse pays of it.
    pub asked: [u32; 2],
    pub paid: [u32; 2],
    /// What food costs that isn't from the granary, and the share of it that is.
    pub food: f32,
    pub from_store: f32,
    /// The part of a farthing that couldn't be asked for food.
    left_over: f32,
}

/// What owners of so many buildings of one kind can ask, and what it brings
/// them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trade {
    /// Farthings for each use of it.
    pub price: f32,
    /// How often theirs is used.
    pub uses: f32,
    /// What is left in a quarter once it is kept up, as a share of its cost.
    pub gains: f32,
}

impl Default for Services {
    fn default() -> Services {
        Services {
            held: None,
            owned: Vec::new(),
            private: [0.0; BUILDINGS],
            left_to_owners: [false; BUILDINGS],
            cap: f32::INFINITY,
            works: 0.0,
            paid: [0.0; 2],
            store: 0.0,
            store_wanted: 0.0,
            for_hungry: 0.0,
            food_costs: 0.0,
            dear: 0.0,
            used: Used::default(),
            terms: Terms::default(),
        }
    }
}

impl Services {
    /// What the parts are worth that somebody has, in order of their numbers,
    /// where a worker's quarter costs this much.
    pub(crate) fn property(&self, wage: f32, s: &Settings) -> Vec<(u32, f32)> {
        let worth = |x: &Owned| (x.person, x.part * s.plan(x.what).cost * wage);
        let mut all: Vec<(u32, f32)> = self.owned.iter().map(worth).collect();
        all.sort_by_key(|x| x.0);
        all.dedup_by(|next, x| {
            let same = next.0 == x.0;
            x.1 += if same { next.1 } else { 0.0 };
            same
        });
        all
    }

    fn add(&mut self, new: Owned) {
        self.private[new.what as usize] += new.part;
        match self.owned.iter_mut().find(|x| (x.person, x.what) == (new.person, new.what)) {
            Some(x) => x.part += new.part,
            None => self.owned.push(new),
        }
    }

    /// Nobody sits any more who could decide on any of it.
    pub(crate) fn nobody_decides(&mut self) {
        (self.left_to_owners, self.cap) = ([false; BUILDINGS], f32::INFINITY);
        (self.paid, self.store_wanted, self.for_hungry) = ([0.0; 2], 0.0, 0.0);
    }

    /// What the purse should expect to spend on them in a quarter, in farthings.
    fn cost(&self, paid: f32, s: &Settings) -> f32 {
        let v = &s.services;
        let fee = |k: usize| self.paid[k] * self.terms.asked[k] as f32;
        let fees = fee(0) * self.used.visits + fee(1) * self.used.pupils;
        (fees + self.used.relief.min(self.for_hungry * paid) + self.lays_in(v) * self.food_costs) * (1.0 + v.astray)
    }

    /// How much food is to be laid in this quarter: none while it is dear.
    fn lays_in(&self, v: &Providing) -> f32 {
        if self.terms.food > v.buys_below * self.food_costs {
            return 0.0;
        }
        let lacking = (self.store_wanted * self.used.food - self.store).max(0.0);
        (lacking / v.fills_in + self.store * v.spoils).min(lacking)
    }
}

/// Who there is a part of something for.
struct Taker {
    person: u32,
    ambition: u8,
    caution: f32,
}

impl Settlement {
    /// How much of a building is the purse's.
    pub fn public(&self, what: Building) -> f32 {
        (self.stands[what as usize] - self.services.private[what as usize]).max(0.0)
    }

    /// What it costs to put up, in farthings.
    fn costs(&self, what: Building, s: &Settings) -> f32 {
        s.plan(what).cost * self.purse.wage.max(1.0)
    }

    /// The part of one that somebody takes at a time.
    fn part_of(&self, what: Building, s: &Settings) -> f32 {
        1.0 / (s.plan(what).cost / s.services.a_part).ceil()
    }

    /// As it might be found: the mills and the healer's houses have long been
    /// somebody's. They are of the homes that have most.
    pub(crate) fn found_owners(&mut self, place: &Place, quarter: i32, grown: i32, s: &Settings) {
        let mut homes: Vec<(i64, u16)> = (0..).zip(&place.homes).map(|(number, home)| (-home.coins, number)).collect();
        homes.sort_unstable();
        for what in [Building::Mill, Building::HealersHouse] {
            let (stands, part) = (self.stands[what as usize], self.part_of(what, s));
            self.services.left_to_owners[what as usize] = true;
            // (Each has two parts.)
            let of_homes = homes.iter().take((0.5 * stands / part).ceil() as usize);
            let owners: Vec<&Person> = of_homes
                .filter_map(|home| place.people.iter().find(|p| p.home == home.1 && p.age(quarter) >= grown))
                .collect();
            for p in &owners {
                let part = stands / owners.len() as f32;
                self.services.add(Owned { person: p.id, spouse: p.spouse, what, part });
            }
        }
    }

    /// What owners can ask if they have `private` buildings of a kind, of `all`
    /// there are. Who has the only one asks as much as people will bear. Where
    /// there are more, each asks less, to have the custom.
    pub fn trade(&self, what: Building, private: f32, all: f32, cap: f32, s: &Settings) -> Trade {
        let (x, v, people) = (&self.services, &s.services, self.people as f32);
        // (Where there is none yet they go by what is said of other places.)
        let used = |used: f32, a_head: f32| if self.stands[what as usize] < 0.5 { a_head * people } else { used };
        let (uses, most) = match what {
            // (It can't ask more than it saves, and only saves it for as many as
            // it has the time for.)
            Building::Mill => {
                let enough = (all * s.plan(what).serves / people.max(1.0)).min(1.0);
                (x.used.food * enough, x.food_costs * s.mills_help)
            }
            Building::HealersHouse => (used(x.used.visits, v.visits), v.house_asks),
            Building::School => (used(x.used.pupils, v.pupils), v.school_asks),
            _ => (0.0, 0.0),
        };
        let uses = uses * private / all.max(1e-6);
        if uses <= 0.0 {
            return Trade::default();
        }
        let cost = self.costs(what, s) * private;
        // (A price only pays for as many as there is use for.)
        let of_use = (self.needed(what, s) / all).min(1.0);
        let least = cost * of_use * (s.wear + v.returns) / uses;
        let price = (least + (most - least) / private.max(1.0)).min(least * cap).min(most);
        Trade { price, uses, gains: price * uses / cost - s.wear }
    }

    /// Sets the terms this quarter is lived on: what owners ask, what the purse
    /// pays of it, whether the granary opens, and food for the hungry.
    pub(crate) fn serve(&mut self, c: &mut Conditions, s: &Settings) {
        let v = &s.services;
        if self.services.food_costs == 0.0 {
            // (nobody remembers anything yet)
            (self.services.food_costs, self.services.dear) = (c.food_price as f32, v.dear_at_first);
            self.services.used.food = self.people as f32;
        }
        let x = &self.services;
        // (On average, for everybody who uses one, theirs or the purse's.)
        let tolls = CHARGED.map(|what| {
            let (private, all) = (x.private[what as usize], self.stands[what as usize]);
            let trade = if private > 0.0 { self.trade(what, private, all, x.cap, s) } else { Trade::default() };
            trade.price * (private / all.max(1e-6)).min(1.0)
        });
        let milled = self.share(Building::Mill, s);
        let food = c.food_price as f32 * (1.0 - s.mills_help * milled) + tolls[0] * milled;
        let tolls = [tolls[0] * milled, tolls[1].round(), tolls[2].round()];
        let asked = [c.healer_fee + tolls[1] as u32, c.school_fee + tolls[2] as u32];

        // What the purse has promised, it pays as long as it has the coins.
        let coins = self.purse.coins as f32;
        let pays = |k: usize, uses: f32| (x.paid[k] * asked[k] as f32).round().min(0.25 * coins / uses.max(1.0)) as u32;
        let paid = [pays(0, x.used.visits), pays(1, x.used.pupils)];

        // In dear times a part of what is in the granary is sold at what food
        // usually costs.
        let opens = food > v.opens_from * x.food_costs && x.store >= 1.0;
        let from_store = if opens { (x.store * v.sells / x.used.food.max(1.0)).min(1.0) } else { 0.0 };
        // (Prices are in whole farthings. What is left of one is asked the
        // quarter after.)
        let price = food + (x.food_costs - food) * from_store + x.terms.left_over;
        c.food_price = price.max(0.0) as u32;
        let left_over = price - c.food_price as f32;
        (c.healer_fee, c.school_fee) = (asked[0] - paid[0], asked[1] - paid[1]);
        c.relief += ((x.for_hungry * self.purse.paid).min(0.25 * coins) / price.max(1.0)) as u32;
        self.services.terms = Terms { tolls, asked, paid, food, from_store, left_over };
    }

    /// A quarter has been lived on those terms. Owners get what was paid for
    /// what is theirs, and the purse pays what it said it would.
    pub(crate) fn settle_services(&mut self, conditions: &Conditions, answer: &Answer, quarter: i32, s: &Settings) {
        let (v, t) = (&s.services, self.services.terms);
        let for_so_many = |thousandths: u64| thousandths as f32 / 1000.0;
        let (food, fed) = (for_so_many(answer.food_bought), for_so_many(answer.relief_used));
        let price = conditions.food_price as f32;
        let uses = [food * (1.0 - t.from_store), answer.saw_healer as f32, answer.pupils as f32];
        self.pay_owners(uses, s);

        let fees = t.paid[0] as f32 * uses[1] + t.paid[1] as f32 * uses[2];
        // (The hungry are fed from the granary, as long as it is open.)
        let x = &mut self.services;
        let from_store = if t.from_store > 0.0 { fed.min(x.store) } else { 0.0 };
        x.store -= from_store;
        let sold = (food * t.from_store).min(x.store);
        let coins = (sold * x.food_costs) as i64;
        x.store = (x.store - sold).max(0.0);
        self.flows.granary += coins;
        self.purse.raise(coins);

        let lately = |was: &mut f32, now: f32| *was += (now - *was) * s.remembers;
        let x = &mut self.services;
        lately(&mut x.used.food, food);
        lately(&mut x.used.visits, uses[1]);
        lately(&mut x.used.pupils, uses[2]);
        lately(&mut x.used.relief, fed * price);
        // What food usually costs, people only slowly come to see otherwise.
        // That it has been dear they remember for about a generation.
        let dearer = t.food / x.food_costs.max(1.0);
        x.dear = (x.dear + ((dearer - 1.0).max(0.0) - x.dear) * v.forgets).max(v.told);
        x.food_costs *= dearer.clamp(1.0 - v.gets_used_to, 1.0 + v.gets_used_to);

        let lays_in = x.lays_in(v);
        x.store *= 1.0 - v.spoils;
        let first = x.store < 1.0 && lays_in > 0.0;
        // (Half of the reserve is kept for upkeep.)
        let all = 1.0 + v.astray;
        let spare = self.purse.coins as f32 - fees * all - 0.5 * s.reserve * self.upkeep(s) * self.purse.wage;
        let lays_in = lays_in.min(spare.max(0.0) / (t.food * all).max(1.0));
        self.services.store += lays_in;
        let coins = ((fees + (fed - from_store) * price + lays_in * t.food) * all) as i64;
        let coins = coins.min(self.purse.coins);
        self.purse.spend(coins);
        self.purse.services = coins as f32;
        if first && self.services.store >= 1.0 {
            self.tell(quarter, What::LaysInFood);
        }
    }

    /// Those who have a part in something get what it has brought this quarter,
    /// once it is kept up. Where that is more than it brings, it wears.
    fn pay_owners(&mut self, uses: [f32; 3], s: &Settings) {
        self.services.works = 0.0;
        let mut due: Vec<(u32, f32)> = Vec::new();
        for (k, what) in CHARGED.into_iter().enumerate() {
            let private = self.services.private[what as usize];
            if private <= 0.0 {
                continue;
            }
            let brings = self.services.terms.tolls[k] * uses[k];
            let upkeep = private * self.costs(what, s) * s.wear;
            self.services.works += brings.min(upkeep) / self.purse.wage.max(1.0);
            let left = (brings - upkeep).max(0.0) / private;
            due.extend(self.services.owned.iter().filter(|x| x.what == what).map(|x| (x.person, x.part * left)));
            let worn = (1.0 - brings / upkeep.max(1e-6)).max(0.0) * s.wear;
            self.wears(what, private * worn);
        }
        due.sort_by_key(|x| x.0);
        for of_one in due.chunk_by(|a, b| a.0 == b.0) {
            self.dues.give(of_one[0].0, of_one.iter().map(|x| x.1).sum::<f32>() as i64, For::Earnings);
        }
    }

    /// So much of what owners have of a building falls down.
    fn wears(&mut self, what: Building, by: f32) {
        let (x, b) = (&mut self.services, what as usize);
        let left = if x.private[b] - by < 0.01 { 0.0 } else { 1.0 - by / x.private[b] };
        self.stands[b] = (self.stands[b] - x.private[b] * (1.0 - left)).max(0.0);
        x.private[b] *= left;
        x.owned.iter_mut().filter(|x| x.what == what).for_each(|x| x.part *= left);
        x.owned.retain(|x| x.part > 0.0);
    }

    /// Somebody paid for a part, or for some of it, of something that stands
    /// already or is built for it.
    pub(crate) fn comes_by(&mut self, place: &Place, person: u32, what: Building, part: f32, quarter: i32) {
        let Some(p) = place.people.iter().find(|p| p.id == person).filter(|_| part > 0.0) else { return };
        let before = self.services.private[what as usize];
        self.services.add(Owned { person, spouse: p.spouse, what, part });
        if before < 0.5 && before + part >= 0.5 {
            let alone = self.services.owned.iter().filter(|x| x.what == what).count() == 1;
            self.tell(quarter, What::Private { what, who: Who::of(p, quarter), alone });
        }
    }

    /// Somebody who had a part in something has died or gone away. It is their
    /// wife's or husband's now, or their eldest child's, or else the purse's.
    pub(crate) fn inherits(&mut self, place: &Place, person: u32) {
        let x = &mut self.services;
        let (theirs, others): (Vec<Owned>, Vec<Owned>) = x.owned.iter().partition(|x| x.person == person);
        x.owned = others;
        let Some(spouse) = theirs.first().map(|x| x.spouse) else { return };
        let child = |p: &&Person| p.mother == person || p.father == person;
        let here = || place.people.iter();
        let widowed = here().find(|p| spouse != NOBODY && p.id == spouse);
        let heir = widowed.or_else(|| here().filter(child).min_by_key(|p| (p.born, p.id)));
        for part in theirs {
            x.private[part.what as usize] -= part.part;
            if let Some(heir) = heir {
                x.add(Owned { person: heir.id, spouse: heir.spouse, ..part });
            }
        }
    }

    /// Where something is left to owners and pays, those with coins to spare
    /// take a part in it: in what the purse has, or else in something new. (Once
    /// a year.)
    pub(crate) fn invest(&mut self, place: &Place, conditions: &Conditions, quarter: i32, grown: i32, s: &Settings) {
        let v = &s.services;
        for what in CHARGED {
            let needed = self.needed(what, s);
            if !self.services.left_to_owners[what as usize] || needed <= 0.0 {
                continue;
            }
            let (private, stands) = (self.services.private[what as usize], self.stands[what as usize]);
            let on_sale = stands - private > 0.01;
            let part = self.part_of(what, s);
            let part = if on_sale { part.min(stands - private) } else { part };
            let all = if on_sale { stands } else { stands + part };
            let gains = self.trade(what, private + part, all, self.services.cap, s).gains;
            if gains < 0.5 * v.returns {
                continue;
            }
            let costs = (part * self.costs(what, s)) as i64;
            // (So many that a place has all it needs in some years.)
            let parts = if on_sale { ((stands - private) / part) as usize } else { usize::MAX };
            let parts = parts.min((2.0 * needed).ceil() as usize).max(1);
            for taker in self.takers(place, conditions, costs, parts, quarter, grown) {
                if gains >= v.returns * (0.5 + taker.caution) {
                    let what_for = if on_sale { For::Buys { what, part } } else { For::Builds { what, part } };
                    self.dues.take(taker.person, costs, what_for);
                }
            }
        }
    }

    /// Those with most coins beside what they would keep, if they have enough to
    /// pay so much, one from each home.
    fn takers(
        &self,
        place: &Place,
        conditions: &Conditions,
        costs: i64,
        most: usize,
        quarter: i32,
        grown: i32,
    ) -> Vec<Taker> {
        let living = (conditions.food_price + conditions.firewood_price) as f32 / 1000.0;
        let mut homes: Vec<(i64, usize)> = Vec::new();
        for (number, home) in place.homes.iter().enumerate() {
            let spare = home.coins - (home.need as f32 * living * home.keeps) as i64;
            if home.grown > 0 && spare >= costs && home.coins >= 3 * costs {
                homes.push((-spare, number));
            }
        }
        homes.sort_unstable();
        homes.truncate(most);
        let mut takers: Vec<Option<Taker>> = homes.iter().map(|_| None).collect();
        for p in place.people.iter().filter(|p| !homes.is_empty() && p.age(quarter) >= grown) {
            let Some(at) = homes.iter().position(|home| home.1 == p.home as usize) else { continue };
            if takers[at].as_ref().is_none_or(|taker| p.ambition > taker.ambition) {
                let caution = p.caution as f32 / 255.0;
                takers[at] = Some(Taker { person: p.id, ambition: p.ambition, caution });
            }
        }
        takers.into_iter().flatten().collect()
    }

    /// What those who sit settle for the year: what they leave to owners and how
    /// much those may ask, what the purse pays of a healer's and a school's fee,
    /// and how they see to bad years. To each of them a farthing levied weighs so
    /// many times as much, for the anger it rouses.
    pub(crate) fn decide_services(&mut self, seats: &[Seat], weighs: &[f32], s: &Settings) {
        let v = &s.services;
        if let Some(held) = self.services.held {
            self.services.nobody_decides();
            let x = &mut self.services;
            if held == Held::Public {
                (x.owned, x.private) = (Vec::new(), [0.0; BUILDINGS]);
                (x.paid, x.store_wanted, x.for_hungry) = ([1.0; 2], v.store_most, v.gives);
            }
            for what in CHARGED.map(|what| what as usize) {
                x.left_to_owners[what] = held == Held::Private;
                let wants = &mut self.council.wants[what];
                *wants = if held == Held::Public { wants.max(1e-6) } else { 0.0 };
            }
            return;
        }
        let each = || seats.iter().zip(weighs.iter().copied());
        let agree =
            |asks: &dyn Fn(&Seat, f32) -> f32| agreed(each().map(|(x, levy)| (asks(x, levy), x.weight)).collect());
        // How much more a price weighs than a levy that brings in as much: more
        // for those who earn little.
        let needs = |x: &Seat| x.own() * x.need + (1.0 - x.own()) * self.council.need;
        let thrifty = |x: &Seat| 0.5 + x.thrift();

        // (Without a cap owners get what the others lose. So nobody is against
        // it who owns much of it and speaks for hardly anybody else.)
        let all: f32 = self.services.private.iter().sum();
        let gains = |x: &Seat| {
            let theirs = self.services.owned.iter().filter(|owned| owned.person == x.id);
            x.own() * theirs.map(|owned| owned.part).sum::<f32>() / all.max(1e-6)
        };
        let cap = agree(&|x, _| if gains(x) > 1.0 - x.own() { f32::INFINITY } else { v.cap });
        let left_to_owners = CHARGED.map(|what| {
            let needed = self.needed(what, s);
            let trade = self.trade(what, needed, needed, cap, s);
            let (as_price, cost) = (trade.price * trade.uses, needed * self.costs(what, s));
            // (They would rather leave it as it is.)
            let as_it_is = if self.services.left_to_owners[what as usize] { 1.0 / v.habit } else { v.habit };
            // The purse has to find the coins to build it, or could sell it: that
            // weighs more with the impatient.
            let as_levy = |x: &Seat, levy: f32| cost * (s.wear + v.returns * (1.5 - x.patience())) * levy;
            let rather = |x: &Seat, levy: f32| as_price * needs(x) * as_it_is < as_levy(x, levy) * thrifty(x);
            let ayes: f32 = each().filter(|&(x, levy)| rather(x, levy)).map(|(x, _)| x.weight).sum();
            let pays = needed > 0.0 && trade.gains >= 0.9 * v.returns;
            let all: f32 = seats.iter().map(|x| x.weight).sum();
            pays && (ayes > 0.5 * all || self.council.wants[what as usize] <= 0.0)
        });
        let paid: [f32; 2] = std::array::from_fn(|k| {
            let was = self.services.paid[k];
            let looks_ahead = |x: &Seat| if k == 1 { 0.5 + x.patience() } else { 1.0 };
            let worth = |x: &Seat| needs(x) * (1.0 + v.go_without[k]) * looks_ahead(x) / thrifty(x) / (1.0 + v.astray);
            // (The surer they are, the more of it.)
            let asks = agree(&|x, levy| (0.5 + 2.0 * (worth(x) / levy - 1.0)).clamp(0.0, 1.0));
            was + (asks - was).clamp(-v.changes, v.changes)
        });
        // Food laid in is worth more than it cost when food is dear: how often
        // that is, they judge by what they remember. Till then some spoils, and
        // the coins are missed.
        let store = agree(&|x, levy| {
            let costs = levy * (1.0 + v.astray) * (v.spoils + v.returns * (1.5 - x.patience()));
            let worth = self.services.dear / v.dear_for * v.in_need * (0.5 + x.caution()) * needs(x) / costs;
            (worth - 1.0).clamp(0.0, 1.0) * v.store_most
        });
        let for_hungry = agree(&|x, levy| v.gives * x.attachment() * (1.5 - x.own()) / levy);
        let x = &mut self.services;
        CHARGED.iter().zip(left_to_owners).for_each(|(&what, left)| x.left_to_owners[what as usize] = left);
        (x.cap, x.paid, x.store_wanted, x.for_hungry) = (cap, paid, store, for_hungry);
    }

    /// Farthings a quarter that the purse should expect to spend on all this.
    pub fn for_services(&self, s: &Settings) -> f32 {
        self.services.cost(self.purse.paid, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kind::Kind;
    use econ_agents::founding::Founding;
    use econ_agents::Country;

    /// A village with what it needs, whose people know what food costs.
    fn village(people: u32, s: &Settings) -> Settlement {
        let homes = people / 3;
        let mut x = Settlement { kind: Kind::Village, people, homes, lived_in: homes, ..Settlement::default() };
        x.stands = Building::ALL.map(|what| x.needed(what, s));
        (x.purse.paid, x.purse.wage, x.purse.coins) = (130.0 * people as f32, 200.0, 50_000);
        (x.services.food_costs, x.services.used.food) = (60.0, people as f32);
        x
    }

    #[test]
    fn who_has_the_only_mill_asks_much_and_a_second_one_or_a_cap_brings_it_down() {
        let s = Settings::default();
        let x = village(900, &s);
        let trade = |mills: f32, cap: f32| x.trade(Building::Mill, mills, mills, cap, &s);
        let saves = 60.0 * s.mills_help;
        let (one, two) = (trade(1.0, f32::INFINITY), trade(2.0, f32::INFINITY));
        assert!((one.price - saves).abs() < 1e-4, "{} of {saves} that it saves", one.price);
        assert!(two.price < 0.8 * one.price && two.gains < 0.5 * one.gains);
        let capped = trade(1.0, s.services.cap);
        assert!(capped.price < 0.5 * one.price && capped.gains >= s.services.returns);
        assert!(trade(2.0, s.services.cap).gains < s.services.returns, "nobody builds a second one under a cap");
        // Few pupils can't pay for a school, and many can.
        let school = |people: u32| village(people, &s).trade(Building::School, 0.0, 0.0, f32::INFINITY, &s);
        assert_eq!(school(300).gains, 0.0);
        let gains = |people: u32| {
            let mut x = village(people, &s);
            x.stands[Building::School as usize] = 0.0;
            x.trade(Building::School, 1.0, 1.0, f32::INFINITY, &s).gains
        };
        assert!(gains(300) < s.services.returns && gains(3_000) > s.services.returns);
    }

    #[test]
    fn a_granary_sells_when_food_is_dear_and_is_filled_when_it_is_not() {
        let s = Settings::default();
        let mut x = village(500, &s);
        (x.services.store, x.services.store_wanted) = (400.0, 1.0);
        let mut lived = |times: f32| {
            let mut c = Conditions { food_price: (60.0 * times) as u32, ..Conditions::default() };
            let (stored, coins) = (x.services.store, x.purse.coins);
            x.serve(&mut c, &s);
            x.settle_services(&c, &Answer { food_bought: 450_000, ..Answer::default() }, 1, &s);
            (c.food_price, x.services.store - stored, x.purse.coins - coins)
        };
        let (price, more, coins) = lived(2.0);
        assert!((90..110).contains(&price), "{price} instead of 120");
        assert!(more < -100.0 && coins > 5_000, "{more} sold for {coins}");
        let (price, less, _) = lived(2.0);
        assert!(price > 95 && less > more, "the longer it lasts the less there is");
        let (price, more, coins) = lived(1.0);
        assert!((57..=60).contains(&price) && more > 0.0 && coins < 0, "{more} laid in for {coins}");
    }

    #[test]
    fn what_somebody_owned_goes_to_their_wife_or_husband_or_child_or_else_to_the_purse() {
        let s = Settings::default();
        let founding = Founding { village: (500, 600), ..Founding::default() };
        let country = Country::found(600, &founding, Default::default(), &Conditions::default(), 1, 1);
        let place = country.places.iter().max_by_key(|place| place.people.len()).expect("there are places");
        let mut x = village(place.people.len() as u32, &s);
        let (mill, b) = (Building::Mill, Building::Mill as usize);
        let parent = place.people.iter().find(|p| p.mother != NOBODY).expect("somebody has a mother here").mother;
        let of = |person: u32, spouse: u32| Owned { person, spouse, what: mill, part: 0.25 };
        let nobody_here = u32::MAX - 7;
        let (widowed, lonely) = (place.people[5].id, nobody_here + 1);
        for owned in [of(parent, NOBODY), of(nobody_here, widowed), of(lonely, NOBODY)] {
            x.services.add(owned);
        }
        [parent, nobody_here, lonely].iter().for_each(|&person| x.inherits(place, person));
        let heirs: Vec<u32> = x.services.owned.iter().map(|x| x.person).collect();
        assert_eq!(heirs.len(), 2);
        let child = place.people.iter().find(|p| p.id == heirs[0]).expect("they live here");
        assert!(child.mother == parent && heirs[1] == widowed);
        assert!((x.services.private[b] - 0.5).abs() < 1e-6 && (x.public(mill) - 0.5).abs() < 1e-6);
    }
}
