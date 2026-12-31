//! All the settlements of a country, and how they depend on each other.

use crate::building::Building;
use crate::kind::{Kind, KINDS};
use crate::reach::{new_markets, Areas, Cities, Map};
use crate::settings::Settings;
use crate::settlement::{Settlement, CRAFTS};
use econ_agents::luck::{Ask, Luck};
use econ_agents::person::{FARMING, TRADES, WOODCUTTING};
use econ_agents::{Conditions, Country, Place};

/// Among the places its people have heard of, which one is the town they trade
/// in. (As `econ_agents::moving` has it.)
const TOWN_HEARD_OF: usize = 4;

pub struct Settlements {
    pub list: Vec<Settlement>,
    pub map: Map,
    pub areas: Areas,
    pub cities: Cities,
    pub settings: Settings,
    /// Quarters since the start.
    quarter: i32,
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
    pub fn around(country: &mut Country, settings: Settings, seed: u64) -> Settlements {
        assert_eq!(country.quarter, 0, "the country has only just been founded");
        // (a quarter that never comes, and not the one its people were drawn in)
        let luck = Luck::new(seed, i32::MIN + 1);
        let draw = |number: usize, which: u32| luck.draw(number as u32, Ask::Founding, which);
        let places = country.places.iter().enumerate();
        let found = |(number, place)| Settlement::found(place, [draw(number, 0), draw(number, 1)], &settings);
        let list: Vec<Settlement> = places.map(found).collect();
        let map = Map::new(list.len());
        let (areas, cities) = (Areas::default(), Cities::default());
        let mut all = Settlements { list, map, areas, cities, settings, quarter: 0 };
        all.look_around();
        // (Only now is it known how far each one's market is.)
        for settlement in &mut all.list {
            settlement.stands[Building::Road as usize] = settlement.needed(Building::Road, &all.settings);
        }
        for (place, settlement) in country.places.iter_mut().zip(&all.list) {
            let grown = place.workers.iter().sum::<u32>() as f32;
            fit_trades(place, settlement.livings(grown, &all.settings));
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

    /// Takes in what a quarter's living has made of each place.
    pub fn go_on(&mut self, country: &mut Country) {
        self.quarter += 1;
        assert_eq!(self.quarter, country.quarter, "settlements and people live the same quarters");
        for ((settlement, place), answer) in self.list.iter_mut().zip(&mut country.places).zip(&country.answers) {
            settlement.go_on(place, answer, &self.settings);
            place.town = settlement.kind >= Kind::Town;
        }
        let year_is_over = self.quarter % 4 == 0;
        if year_is_over {
            self.look_around();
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
        let mut areas = Areas::of(&self.map, &people, &planned);
        let village = |place: usize| self.list[place].kind >= Kind::Village && !planned[place];
        let new = new_markets(&self.map, &people, &mut areas, (s.market_opens, s.market_keeps), village);
        for (place, settlement) in self.list.iter_mut().enumerate() {
            settlement.to_market = self.areas.far[place];
            settlement.market_people = self.areas.custom[place];
            settlement.city_people = self.cities.custom[place];
            settlement.market_wanted = new.contains(&place) || planned[place] && areas.custom[place] >= s.market_keeps;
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
        for (number, x) in self.list.iter().enumerate() {
            census.settlements[x.kind as usize] += 1;
            census.people[x.kind as usize] += x.people as u64;
            if x.people > census.largest.1 {
                census.largest = (number, x.people);
            }
            census.homes += x.homes as u64;
            census.lived_in += x.lived_in as u64;
            census.built += x.built as u64;
            census.fallen += x.fallen as u64;
        }
        census
    }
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
