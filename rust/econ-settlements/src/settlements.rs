//! All the settlements of a country, and how they depend on each other.

use crate::building::Building;
use crate::chronicle::What;
use crate::council::Given;
use crate::industry::{Industry, INDUSTRIES};
use crate::kind::{Kind, KINDS};
use crate::land::{self, Site};
use crate::raids::Said;
use crate::reach::{new_markets, Areas, Cities, Map};
use crate::say::RULES;
use crate::settings::Settings;
use crate::settlement::{Settlement, CRAFTS};
use econ_agents::luck::{Ask, Luck};
use econ_agents::person::{FARMING, TRADES, WOODCUTTING};
use econ_agents::{Conditions, Country, Place};
use std::sync::Mutex;

/// Among the places its people have heard of, which one is the town they trade
/// in. (As `econ_agents::moving` has it.)
const TOWN_HEARD_OF: usize = 4;

pub struct Settlements {
    pub list: Vec<Settlement>,
    pub map: Map,
    pub areas: Areas,
    pub cities: Cities,
    /// How much the country wants of what each industry makes, against the
    /// usual. (The economy's to say, once there is one.)
    pub wanted: [f32; INDUSTRIES],
    pub settings: Settings,
    /// Quarters since the start.
    quarter: i32,
    seed: u64,
    /// How many people each had a year ago.
    a_year_ago: Vec<u32>,
    /// What is said of robbery at each place's market. (Kept where the market
    /// is.)
    pub(crate) said: Vec<Said>,
}

/// How many there are of each kind, and what stands in them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Census {
    pub settlements: [u32; KINDS],
    pub people: [u64; KINDS],
    /// The number of the largest settlement, and its people.
    pub largest: (usize, u32),
    pub homes: u64,
    pub lived_in: u64,
    /// Homes built and fallen down since the start.
    pub built: u64,
    pub fallen: u64,
    /// Of villages, towns and cities with a council, how many are governed how.
    pub ruled: [u32; RULES],
    /// The share of all pay that is levied.
    pub levied: f64,
    /// Farthings in all purses, and raised and spent since the start.
    pub purses: i64,
    pub raised: i64,
    pub spent: i64,
}

impl Census {
    pub fn all_people(&self) -> u64 {
        self.people.iter().sum()
    }

    /// The share of people who live in towns and cities.
    pub fn in_towns(&self) -> f64 {
        let towns = self.people[Kind::Town as usize] + self.people[Kind::City as usize];
        towns as f64 / self.all_people().max(1) as f64
    }
}

impl Settlements {
    /// Settles the places of a country that has just been founded: gives each
    /// its land and what stands there, and its people the trades there is a
    /// living for.
    pub fn around(country: &mut Country, usual: &Conditions, settings: Settings, seed: u64) -> Settlements {
        assert_eq!(country.quarter, 0, "the country has only just been founded");
        // (a quarter that never comes, and not the one its people were drawn in)
        let luck = Luck::new(seed, i32::MIN + 1);
        let draw = |number: usize, which: u32| luck.draw(number as u32, Ask::Founding, which);
        let map = Map::new(country.places.len());
        let sites = land::lay_out(&map, country.places.len(), &luck, &settings);
        settle_where_it_is_best(&mut country.places, &sites);
        let both = country.places.iter().zip(sites).enumerate();
        let found =
            |(number, (place, site))| Settlement::found(place, site, [draw(number, 0), draw(number, 1)], &settings);
        let list: Vec<Settlement> = both.map(found).collect();
        let (areas, cities) = (Areas::default(), Cities::default());
        let a_year_ago = list.iter().map(|x| x.people).collect();
        let said = vec![Said::unheard_of(&settings.policing); list.len()];
        let wanted = [1.0; INDUSTRIES];
        let mut all = Settlements { list, map, areas, cities, wanted, settings, quarter: 0, seed, a_year_ago, said };
        all.look_around();
        // (Only now is it known how far each one's market is.)
        for settlement in &mut all.list {
            settlement.stands[Building::Road as usize] = settlement.needed(Building::Road, &all.settings);
        }
        let country_grown = country.settings().grown * 4;
        for (place, settlement) in country.places.iter_mut().zip(&mut all.list) {
            let grown = place.workers.iter().sum::<u32>() as f32;
            fit_trades(place, settlement.livings(grown, &all.settings));
            settlement.found_purse(place, usual, &all.settings);
            if all.settings.governing.councils {
                settlement.services.held = all.settings.services.held;
                settlement.found_owners(place, country.quarter, country_grown, &all.settings);
            }
            place.town = settlement.kind >= Kind::Town;
        }
        all
    }

    /// What is handed in for each place this quarter, when things are as
    /// `usual` in the country.
    pub fn conditions(&self, country: &Country, usual: &Conditions) -> Vec<Conditions> {
        let both = self.list.iter().zip(&country.places);
        both.map(|(settlement, place)| settlement.conditions(place, usual, &self.settings)).collect()
    }

    /// Sets the terms on which each place offers what it does (fees, tolls, food
    /// in dear times), once it is known what the quarter is like.
    pub fn serve(&mut self, conditions: &mut [Conditions]) {
        self.list.iter_mut().zip(conditions).for_each(|(settlement, c)| settlement.serve(c, &self.settings));
    }

    /// Takes in what a quarter's living under these `conditions` has made of
    /// each place.
    pub fn go_on(&mut self, country: &mut Country, conditions: &[Conditions]) {
        self.quarter += 1;
        assert_eq!(self.quarter, country.quarter, "settlements and people live the same quarters");
        // (not the luck its people have)
        let luck = Luck::new(self.seed ^ 0x5E77_1E55, self.quarter);
        let s = &self.settings;
        let (seen, quarter) = (&*country, self.quarter);
        let said: Vec<Said> = (0..self.list.len()).map(|place| self.said[self.meets_at(place)]).collect();
        let given = share_out(&mut self.list, country.cores, seen.people(), |number, settlement, given| {
            let (place, answer) = (&seen.places[number], &seen.answers[number]);
            settlement.go_on(place, &conditions[number], answer, quarter, s);
            // (each place at its own time of the year)
            if (quarter + number as i32) % 4 == 0 {
                settlement.invest(place, &conditions[number], quarter, seen.settings().grown * 4, s);
            }
            given.extend(settlement.lose(&answer.left_office, place, quarter, &luck, &s.governing));
            if s.policing.crime {
                settlement.tempt(seen, number, &conditions[number], said[number], &luck, &s.policing);
            }
        });
        give(country, given);
        if self.settings.policing.crime {
            self.rob(country, &luck);
        }
        for (settlement, place) in self.list.iter().zip(&mut country.places) {
            place.town = settlement.kind >= Kind::Town;
        }
        let year_is_over = self.quarter % 4 == 0;
        if year_is_over {
            self.look_around();
            let (s, seen, before) = (&self.settings, &*country, &self.a_year_ago);
            let given = share_out(&mut self.list, country.cores, seen.people(), |number, settlement, given| {
                let lost = 1.0 - settlement.people as f32 / before[number].max(1) as f32;
                if lost >= 0.15 && before[number] >= s.people_from[Kind::Village as usize] {
                    settlement.tell(quarter, What::Lost((lost * 100.0) as u8));
                }
                given.extend(settlement.hold_council(seen, number, &conditions[number], &luck, s));
            });
            give(country, given);
            self.a_year_ago = self.list.iter().map(|x| x.people).collect();
        }
        // (The agents make up whom they have heard of as they live the first quarter.)
        if year_is_over || self.quarter == 1 {
            self.tell_of_towns(country);
        }
    }

    /// Once a year: who trades where, and where a new market would do well.
    fn look_around(&mut self) {
        let s = &self.settings;
        let people: Vec<u32> = self.list.iter().map(|x| x.people).collect();
        let has_market: Vec<bool> = self.list.iter().map(Settlement::has_market).collect();
        self.areas = Areas::of(&self.map, &people, &has_market);
        let town = |place: usize| self.list[place].kind >= Kind::Town;
        self.cities.renew(&self.map, &self.areas, (s.city_opens, s.city_keeps), town);
        // Those that are being laid out count as there when others are planned.
        let planned: Vec<bool> = self.list.iter().map(|x| x.has_market() || x.market_wanted).collect();
        let as_it_is = planned == has_market;
        let mut areas = if as_it_is { self.areas.clone() } else { Areas::of(&self.map, &people, &planned) };
        let village = |place: usize| self.list[place].kind >= Kind::Village && !planned[place];
        let new = new_markets(&self.map, &people, &mut areas, (s.market_opens, s.market_keeps), village);
        for (place, settlement) in self.list.iter_mut().enumerate() {
            settlement.to_market = self.areas.far[place];
            settlement.market_people = self.areas.custom[place];
            settlement.city_people = self.cities.custom[place];
            settlement.market_wanted = new.contains(&place) || planned[place] && areas.custom[place] >= s.market_keeps;
        }
        self.share_out_work();
    }

    /// What the country wants made goes to those who make it best: at the
    /// richest mines, and in the market towns with the most sheep around.
    fn share_out_work(&mut self) {
        let plans = &self.settings.industries;
        let mut draws = vec![[0.0f32; INDUSTRIES]; self.list.len()];
        for (place, settlement) in self.list.iter().enumerate() {
            for deposit in &settlement.site.deposits {
                // (nobody digs beside an empty site)
                let worked = (settlement.people > 0) as u32 as f32;
                draws[place][deposit.industry as usize] = worked * deposit.draws(plans);
            }
            if let Some(market) = draws.get_mut(self.areas.market[place] as usize) {
                market[Industry::Cloth as usize] += settlement.sheep;
            }
        }
        let people = self.list.iter().map(|x| x.people as u64).sum::<u64>() as f32;
        for industry in Industry::ALL.map(|i| i as usize) {
            let all: f32 = draws.iter().map(|draws| draws[industry]).sum();
            let work = people * self.wanted[industry] / plans[industry].feeds;
            for (settlement, draws) in self.list.iter_mut().zip(&draws) {
                settlement.jobs[industry] = if all > 0.0 { work * draws[industry] / all } else { 0.0 };
            }
        }
    }

    /// People hear of the town they trade in, and those of a market town of the
    /// city it looks to.
    fn tell_of_towns(&self, country: &mut Country) {
        for (number, place) in country.places.iter_mut().enumerate() {
            let market = self.areas.market[number];
            let town = if market as usize == number {
                self.cities.look_to(&self.map, number).map(|(city, _)| city).filter(|&city| city as usize != number)
            } else {
                ((market as usize) < self.list.len()).then_some(market)
            };
            // (a neighbour is heard of anyway)
            if let Some(town) = town.filter(|town| !place.heard[..TOWN_HEARD_OF].contains(town)) {
                place.heard[TOWN_HEARD_OF] = town;
            }
        }
    }

    pub fn census(&self) -> Census {
        let mut census = Census::default();
        let paid: f64 = self.list.iter().map(|x| x.purse.paid as f64).sum();
        for (number, x) in self.list.iter().enumerate() {
            census.settlements[x.kind as usize] += 1;
            census.people[x.kind as usize] += x.people as u64;
            if x.kind >= Kind::Village && x.council.sits() {
                census.ruled[x.council.rule as usize] += 1;
            }
            if x.people > census.largest.1 {
                census.largest = (number, x.people);
            }
            census.homes += x.homes as u64;
            census.lived_in += x.lived_in as u64;
            census.built += x.built as u64;
            census.fallen += x.fallen as u64;
            census.levied += (x.purse.levy * x.purse.paid) as f64 / paid.max(1.0);
            census.purses += x.purse.coins;
            census.raised += x.purse.raised;
            census.spent += x.purse.spent;
        }
        census
    }
}

/// The agents' first villages are as large as luck has it, wherever they lie.
/// Moves the largest to the best sites. (Towns stay where they are, spread
/// evenly. Nobody has lived a day yet, so it is only a matter of numbering.)
fn settle_where_it_is_best(places: &mut [Place], sites: &[Site]) {
    let mut best: Vec<usize> = (0..places.len()).filter(|&number| !places[number].town).collect();
    let mut villages: Vec<Place> = best.iter().map(|&number| std::mem::take(&mut places[number])).collect();
    best.sort_by(|&a, &b| sites[b].worth.total_cmp(&sites[a].worth).then(a.cmp(&b)));
    villages.sort_by_key(|village| std::cmp::Reverse(village.people.len()));
    best.into_iter().zip(villages).for_each(|(number, village)| places[number] = village);
}

/// The agents' first people have the same trades everywhere. Gives those of
/// one place the trades there is a living for: where a trade has too many some
/// of them farm, and where crafts or woods have room some farmers take them up.
/// (Nobody becomes a healer or teacher so, for it takes schooling.) Whole homes
/// at a time, as at the founding a home has one trade.
fn fit_trades(place: &mut Place, livings: [f32; TRADES]) {
    let mut wanted: [i64; TRADES] = std::array::from_fn(|t| livings[t] as i64 - place.workers[t] as i64);
    let mut trade_of: Vec<u8> = vec![FARMING as u8; place.homes.len()];
    place.people.iter().for_each(|p| trade_of[p.home as usize] = p.trade);
    let trades: Vec<u8> = trade_of
        .iter()
        .zip(&place.homes)
        .map(|(&now, home)| {
            let (now, grown) = (now as usize, home.grown as i64);
            let to = if now != FARMING {
                if wanted[now] < 0 {
                    FARMING
                } else {
                    now
                }
            } else {
                [CRAFTS, WOODCUTTING].into_iter().find(|&t| wanted[t] >= grown.max(1)).unwrap_or(FARMING)
            };
            if to != now {
                (wanted[now], wanted[to]) = (wanted[now] + grown, wanted[to] - grown);
                place.workers[now] -= grown as u32;
                place.workers[to] += grown as u32;
            }
            to as u8
        })
        .collect();
    place.people.iter_mut().for_each(|p| p.trade = trades[p.home as usize]);
}

/// Who is given which office, and where.
type Offices = Vec<(u32, Given)>;

fn give(country: &mut Country, offices: Offices) {
    for (place, (number, office)) in offices {
        country.places[place as usize].people[number as usize].office = office;
    }
}

/// Settlements a core takes at a time, and people in a country too small to be
/// worth sharing out.
const AT_A_TIME: usize = 32;
const TOO_FEW: u64 = 300_000;

/// Goes over all settlements, shared out among cores. Each sees to itself only,
/// so it makes no difference which core takes it. Gives back the offices that
/// change hands.
fn share_out(
    list: &mut [Settlement],
    cores: usize,
    people: u64,
    see_to: impl Fn(usize, &mut Settlement, &mut Vec<Given>) + Sync,
) -> Offices {
    let lots = Mutex::new(list.chunks_mut(AT_A_TIME).enumerate());
    let work = || {
        let (mut offices, mut given) = (Offices::new(), Vec::new());
        loop {
            let Some((lot, settlements)) = lots.lock().expect("no core has failed").next() else { break offices };
            for (k, settlement) in settlements.iter_mut().enumerate() {
                let number = lot * AT_A_TIME + k;
                see_to(number, settlement, &mut given);
                offices.extend(given.drain(..).map(|given| (number as u32, given)));
            }
        }
    };
    if cores == 1 || people < TOO_FEW {
        return work();
    }
    std::thread::scope(|scope| {
        let others: Vec<_> = (1..cores).map(|_| scope.spawn(work)).collect();
        let mut offices = work();
        others.into_iter().for_each(|other| offices.extend(other.join().expect("no core has failed")));
        offices
    })
}
