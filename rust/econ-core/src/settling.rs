//! New villages on empty land (Python's `SettlingConfig`).
//!
//! The villages of a region leave gaps between them that nobody farms: woods,
//! heaths, wet ground. As the country around such a gap fills up, a lord who
//! wants tenants opens it to settlers, if what they will pay him is worth
//! what he lays out for them (see `dues`), and farming families short of land
//! come from the villages near by to clear it. They bring their stores, tools
//! and ways of working; the first years they live as much from those as from
//! their fields, and clear more land every year. From then on theirs is a
//! village like any other: people marry, die and move there as elsewhere.
//!
//! The gaps are found from the map alone, so every run on a map has the
//! same sites under the same names, whichever of them it settles and when.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::config::{Config, SettlingConfig, VillageConfig};
use crate::crafts;
use crate::dues::Venture;
use crate::environment;
use crate::geography::{self, Geography};
use crate::grid::div_or;
use crate::households;
use crate::market;
use crate::new_towns::{self, TownSite};
use crate::population::NO_JOB;
use crate::rng::{RandomStreams, Rng};
use crate::rules;
use crate::world::World;

/// A gap between the villages where another could stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    /// Its number among the map's sites, the widest gap first.
    pub number: usize,
    pub x: f64,
    pub y: f64,
    /// The nearest place, which a path would lead to.
    pub near: usize,
    pub terrain: String,
    /// Farmland its ground makes once it is cleared, in plots.
    pub land: f64,
}

impl Site {
    /// The site as a place of the map, with nobody in it.
    fn as_village(&self) -> VillageConfig {
        VillageConfig {
            name: format!("Newland {}", self.number + 1),
            population: 0,
            land: self.land,
            initial_food_months: 0.0,
            x: self.x,
            y: self.y,
            terrain: self.terrain.clone(),
            kind: "village".into(),
            border: false,
            stronghold: false,
            resources: Vec::new(),
        }
    }
}

/// The empty land of a region, and what draws people to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Settling {
    /// The sites nobody has settled yet.
    pub sites: Vec<Site>,
    /// And those where a market town could stand (see `new_towns`).
    pub towns: Vec<TownSite>,
    /// How many places there were at the start: those after them are new.
    pub first: usize,
    /// How many sites there were, for villages and towns.
    pub all: usize,
    /// The site each new place stands on, in the order they were founded.
    pub settled: Vec<usize>,
    /// Per place: plots of waste its people can still clear.
    pub waste: Vec<f64>,
    /// Per place, last month: how well a farm hand's pay feeds a family.
    pub on_hire: Vec<f64>,
    /// And how well a holding of fresh land would, at the usual density,
    /// farmed as people farm there.
    pub on_fresh_land: Vec<f64>,
    /// How good a living each place gives, by its wage or its land.
    pub living: Vec<f64>,
    /// The country people a market town serves on average, where the land
    /// holds its usual number of people.
    pub usually_served: f64,
}

/// Families who set out together.
#[derive(Clone, Debug, PartialEq)]
pub struct Party {
    pub to: Goal,
    pub families: Vec<usize>,
    /// The place most of them leave.
    pub from: usize,
    /// What the lords of the places around lay out for them, each from his
    /// purse (see `dues`).
    pub paid: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// An empty site, by its number.
    Site(usize),
    /// A village that had died out.
    Village(usize),
    /// A site for a market town, by its number.
    Town(usize),
}

/// A village founded this month (or settled `again`), or a market town.
#[derive(Clone, Debug, PartialEq)]
pub struct Founded {
    pub place: usize,
    pub families: usize,
    pub people: f64,
    pub from: usize,
    pub again: bool,
    /// The villages that trade in it from now on, if it is a market town.
    pub trade: Option<usize>,
    /// Coins the lords laid out for it.
    pub outlay: f64,
}

/// Whom this month's founders left, and where they went, per place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Founding {
    pub villages: Vec<Founded>,
    pub left: Vec<f64>,
    pub arrived: Vec<f64>,
}

impl Settling {
    /// The sites of a map with market towns, if villages or towns can be
    /// founded.
    pub fn start(config: &Config, geo: &Geography) -> Option<Settling> {
        if !(config.settling.enabled || config.new_towns.enabled) || !geo.has_towns() {
            return None;
        }
        let n = geo.x.len();
        // (those for villages are listed even if none may be founded, so
        // that a site for a town is the same column in every run)
        let sites = sites(config, geo);
        let mut towns = Vec::new();
        if config.new_towns.enabled {
            let mut settled = config.clone();
            sites.iter().for_each(|site| add_to_map(&mut settled, site));
            towns = new_towns::sites(config, &settled).expect("a site on a map that was sound without it");
        }
        Some(Settling {
            first: n,
            all: sites.len() + towns.len(),
            sites,
            towns,
            settled: Vec::new(),
            waste: vec![0.0; n],
            on_hire: vec![0.0; n],
            on_fresh_land: vec![0.0; n],
            living: vec![0.0; n],
            usually_served: new_towns::usually_served(config, geo),
        })
    }

    /// Per-place `values` of a world laid out as `with_sites` lists its
    /// places: those there were, then every site, with nothing where nobody
    /// has settled. So the same column is the same place in every run.
    pub fn laid_out(&self, values: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; self.first + self.all];
        out[..self.first].copy_from_slice(&values[..self.first]);
        for (value, &number) in values[self.first..].iter().zip(&self.settled) {
            out[self.first + number] = *value;
        }
        out
    }

    /// The farmland of each place with the waste it has to clear: what a
    /// newcomer sees.
    pub fn with_waste(&self, land: &[f64]) -> Vec<f64> {
        land.iter().zip(&self.waste).map(|(l, w)| l + w).collect()
    }
}

/// `config` with every site of its map as a place of its own, with nobody
/// in it, and the path to it: all the places a run of it may come to have.
pub fn with_sites(config: &Config) -> Result<Config, String> {
    let mut out = config.clone();
    if config.map.enabled {
        if let Some(settling) = Settling::start(config, &geography::build(config)?) {
            settling.sites.iter().for_each(|site| add_to_map(&mut out, site));
            settling.towns.iter().for_each(|site| new_towns::add_to_map(&mut out, site));
        }
    }
    Ok(out)
}

fn add_to_map(config: &mut Config, site: &Site) {
    config.map.roads.push((site.near, config.villages.len()));
    config.villages.push(site.as_village());
}

/// The gaps of a map wide enough for a village, the widest first.
fn sites(config: &Config, geo: &Geography) -> Vec<Site> {
    let cfg = &config.settling;
    let villages: Vec<usize> = (0..geo.x.len()).filter(|&v| !geo.town[v]).collect();
    if villages.is_empty() {
        return Vec::new();
    }
    let land: Vec<f64> = config.villages.iter().map(|v| v.land).collect();
    let usual = geo.usual_land(&land);
    let ordinary = villages.iter().map(|&v| usual[v]).sum::<f64>() / villages.len() as f64;
    let most = (cfg.most * villages.len() as f64).round() as usize;
    let plain = &config.map.terrains[0].name;
    gaps(geo, cfg.gap_km, most)
        .into_iter()
        .enumerate()
        .map(|(number, (x, y))| {
            let distance = |v: usize| (geo.x[v] - x).hypot(geo.y[v] - y);
            let nearest = |among: &mut dyn Iterator<Item = usize>| {
                among.min_by(|&a, &b| distance(a).total_cmp(&distance(b))).expect("there are villages")
            };
            // The country is as around the nearest village; but the river
            // and the shore have been settled all along them.
            let around = &config.villages[nearest(&mut villages.iter().copied())].terrain;
            let terrain = if around == "valley" || around == "coast" { plain } else { around };
            let arable = config.map.terrain_index(terrain).map_or(1.0, |t| config.map.terrains[t].arable);
            let decimals = |value: f64, scale: f64| (value * scale).round() / scale;
            Site {
                number,
                x: decimals(x, 100.0),
                y: decimals(y, 100.0),
                near: nearest(&mut (0..geo.x.len())),
                terrain: terrain.clone(),
                land: decimals(cfg.size * ordinary * arable, 10.0),
            }
        })
        .collect()
}

/// Points within the bounds of the map at least `gap_km` from every place
/// and from each other, each as far from them as any left (at most `most`).
fn gaps(geo: &Geography, gap_km: f64, most: usize) -> Vec<(f64, f64)> {
    if gap_km <= 0.0 {
        return Vec::new();
    }
    let bounds = |at: &[f64]| at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
    let ((left, right), (bottom, top)) = (bounds(&geo.x), bounds(&geo.y));
    // Places in squares, to find the nearest without looking at them all.
    let mut squares: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
    let square = |x: f64, y: f64| ((x / gap_km).floor() as i64, (y / gap_km).floor() as i64);
    for (&x, &y) in geo.x.iter().zip(&geo.y) {
        squares.entry(square(x, y)).or_default().push((x, y));
    }
    let widest = (((right - left).max(top - bottom)) / gap_km) as i64 + 2;
    let nearest = |squares: &HashMap<(i64, i64), Vec<(f64, f64)>>, x: f64, y: f64| {
        let (i, j) = square(x, y);
        let mut best = f64::INFINITY;
        for ring in 0..=widest {
            for (di, dj) in (-ring..=ring).flat_map(|a| (-ring..=ring).map(move |b| (a, b))) {
                if di.abs().max(dj.abs()) == ring {
                    for &(px, py) in squares.get(&(i + di, j + dj)).into_iter().flatten() {
                        best = best.min((px - x).hypot(py - y));
                    }
                }
            }
            if best <= ring as f64 * gap_km {
                break; // (whatever lies in a farther ring is farther than this)
            }
        }
        best
    };
    let step = gap_km / 8.0;
    let (across, up) = (((right - left) / step) as i64, ((top - bottom) / step) as i64);
    let point = |k: i64| (left + (k % (across + 1)) as f64 * step, bottom + (k / (across + 1)) as f64 * step);
    // (distances in millimetres, so that they can be put in order)
    let how_far = |km: f64| (km * 1e6).round() as i64;
    let mut open: BinaryHeap<(i64, Reverse<i64>)> = (0..(across + 1) * (up + 1))
        .filter_map(|k| {
            let (x, y) = point(k);
            let away = nearest(&squares, x, y);
            (away >= gap_km).then(|| (how_far(away), Reverse(k)))
        })
        .collect();
    let mut found = Vec::new();
    while let Some((was, Reverse(k))) = open.pop() {
        if found.len() >= most {
            break;
        }
        let (x, y) = point(k);
        let away = nearest(&squares, x, y);
        if how_far(away) < was {
            // (a site taken since lies nearer)
            if away >= gap_km {
                open.push((how_far(away), Reverse(k)));
            }
            continue;
        }
        found.push((x, y));
        squares.entry(square(x, y)).or_default().push((x, y));
    }
    found
}

/// The chance that someone opens a site to settlers this year, by how
/// crowded the villages around it are (1: the usual density).
pub fn opening_chance(crowding: f64, cfg: &SettlingConfig) -> f64 {
    1.0 - (-cfg.opening * (crowding - 1.0).max(0.0)).exp()
}

/// How well a holding of fresh land would feed a family, given how well the
/// place's `land_feeds` its people, the share of its workers who `farm` it,
/// how `crowded` they are on it and how fertile it is: there all would
/// farm, as crowded as is usual.
pub fn on_fresh_land(land_feeds: f64, farm: f64, crowded: f64, soil: f64, config: &Config) -> f64 {
    let labour = config.food.labor_share;
    div_or(land_feeds * crowded.powf(1.0 - labour), farm.powf(labour) * soil, 0.0)
}

/// Who sets out this year, and where to. Each site has its own luck each
/// year, so that a site opened in one run of a pair is opened in the other,
/// if it is as crowded there.
pub fn parties(world: &World, config: &Config, streams: &RandomStreams) -> Vec<Party> {
    let Some(settling) = world.settling.as_ref().filter(|_| config.settling.enabled) else {
        return Vec::new();
    };
    let (cfg, geo) = (&config.settling, &world.geo);
    let n = world.n_locations();
    let people = rules::people_by_location(&world.population, n);
    let feeds: Vec<f64> = geo.usual_land(&world.land).iter().map(|l| l * config.environment.people_per_plot).collect();
    let village = |v: usize| !geo.town[v] && people[v] > 0.0;
    let empty = settling.sites.iter().map(|s| (Goal::Site(s.number), s.x, s.y));
    let died_out = (0..n)
        .filter(|&v| !geo.town[v] && people[v] == 0.0 && world.land[v] > 0.0)
        .map(|v| (Goal::Village(v), geo.x[v], geo.y[v]));
    let mut ready: Option<Vec<bool>> = None; // (looked for only once somewhere is opened)
    let mut purses = world.lord.purse.clone();
    let mut parties = Vec::new();
    for (to, x, y) in empty.chain(died_out) {
        let away: Vec<f64> = (0..n).map(|v| (geo.x[v] - x).hypot(geo.y[v] - y)).collect();
        let near: Vec<bool> = (0..n).map(|v| village(v) && away[v] <= cfg.reach_km).collect();
        let within = |of: &[f64]| (0..n).filter(|&v| near[v]).map(|v| of[v]).sum::<f64>();
        let crowding = div_or(within(&people), within(&feeds), 0.0);
        let rng = &mut match to {
            Goal::Site(number) => streams.apart("settling", number, world.month),
            Goal::Village(v) if v < settling.first => streams.apart("settling again", v, world.month),
            Goal::Village(v) => streams.apart("settling", settling.settled[v - settling.first], world.month),
            Goal::Town(_) => unreachable!("nobody farms in a town"),
        };
        if rng.random() >= opening_chance(crowding, cfg) {
            continue;
        }
        // (a lord reckons on what all its land will bring once it is cleared)
        let land = match to {
            Goal::Village(v) => world.land[v] + settling.waste[v],
            _ => settling.sites.iter().find(|s| Goal::Site(s.number) == to).expect("an empty site").land,
        };
        let by_land = |worth: &[f64]| {
            let all: f64 = (0..n).filter(|&v| near[v]).map(|v| world.land[v] * worth[v]).sum();
            div_or(all, within(&world.land), 0.0)
        };
        let venture = Venture {
            families: cfg.party as f64,
            wage: by_land(&world.wage_level),
            rents: config.dues.land_rent * land * by_land(&world.dues.plot_rent),
            tolls: 0.0,
        };
        let Some(paid) = venture.laid_out(&mut purses, &near, config) else {
            continue;
        };
        let ready = ready.get_or_insert_with(|| who_would_go(world, settling, config));
        match drawn(ready, &near, (x, y), cfg.party, world, config, rng) {
            Some((families, from)) => parties.push(Party { to, families, from, paid }),
            None => paid.iter().for_each(|&(v, coins)| purses[v] += coins), // (nobody to pay)
        }
    }
    parties
}

/// `party` of the families who are `ready` to go and live in the places
/// `near`, drawn one after another, the nearer to the site at `to` the
/// likelier, and the place most of them live in; none if there are too few.
/// They are no longer ready.
pub fn drawn(
    ready: &mut [bool],
    near: &[bool],
    to: (f64, f64),
    party: i64,
    world: &World,
    config: &Config,
    rng: &mut Rng,
) -> Option<(Vec<usize>, usize)> {
    let (geo, home) = (&world.geo, &world.households.location);
    let mut order: Vec<(f64, usize)> = (0..ready.len())
        .filter(|&h| ready[h] && near[home[h] as usize])
        .map(|h| {
            let away = (geo.x[home[h] as usize] - to.0).hypot(geo.y[home[h] as usize] - to.1);
            let likelier = (-away / config.migration.distance_km).exp();
            (-(1.0 - rng.random()).ln() / likelier, h)
        })
        .collect();
    let party = party.max(1) as usize;
    if order.len() < party {
        return None;
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut families: Vec<usize> = order[..party].iter().map(|&(_, h)| h).collect();
    families.sort_unstable();
    families.iter().for_each(|&h| ready[h] = false);
    let mut by_home = vec![0usize; near.len()];
    families.iter().for_each(|&h| by_home[home[h] as usize] += 1);
    let from = (0..near.len()).fold(0, |best, v| if by_home[v] > by_home[best] { v } else { best });
    Some((families, from))
}

/// The families who would leave for a holding on empty land.
fn who_would_go(world: &World, settling: &Settling, config: &Config) -> Vec<bool> {
    let cfg = &config.settling;
    let (pop, hh) = (&world.population, &world.households);
    let farming = config.farming() as i16;
    let farm_it = market::by_household(pop, hh.len(), |i| (pop.job[i] == farming) as u8 as f64);
    let size = households::sizes(pop, hh.len());
    let has = stakes(world, config);
    // (what is theirs of a harvest there once they pay rent for the land)
    let rent = if config.dues.enabled { config.dues.land_rent } else { 0.0 };
    let theirs = 1.0 - (1.0 - config.food.labor_share) * rent;
    (0..hh.len())
        .map(|h| {
            let v = hh.location[h] as usize;
            let usual_holding = size[h] / config.environment.people_per_plot * world.geo.arable[v];
            has[h].hands >= 2.0
                && farm_it[h] > 0.0
                && hh.land[h] < cfg.little * usual_holding
                && hh.debt[h] <= 0.0
                && !world.geo.town[v]
                && has[h].stores >= cfg.stake_months * has[h].need
                && theirs * settling.on_fresh_land[v] > cfg.better * settling.on_hire[v]
        })
        .collect()
}

/// What a family has to start elsewhere with.
pub struct Stake {
    /// Its people of working age.
    pub hands: f64,
    /// Rations in store, or that its coins would buy.
    pub stores: f64,
    /// Rations it needs a month.
    pub need: f64,
}

pub fn stakes(world: &World, config: &Config) -> Vec<Stake> {
    let (pop, hh) = (&world.population, &world.households);
    let need_rows = rules::food_need(pop, config);
    let need = market::by_household(pop, hh.len(), |i| need_rows[i]);
    let hands = grown_workers(world, config);
    let price = world.food_price();
    (0..hh.len())
        .map(|h| {
            let stores = hh.grain[h] + div_or(hh.money[h], price[hh.location[h] as usize], 0.0);
            Stake { hands: hands[h], stores, need: need[h] }
        })
        .collect()
}

/// People of working age in each family.
fn grown_workers(world: &World, config: &Config) -> Vec<f64> {
    let demo = &config.demography;
    let pop = &world.population;
    market::by_household(pop, world.households.len(), |i| {
        let age = pop.age_years(i) as i64;
        if age >= demo.adult_age && age < demo.retirement_age {
            pop.count[i] as f64
        } else {
            0.0
        }
    })
}

/// The parties settle where they are bound for: the sites among them become
/// places of the world and of `config`'s map.
pub fn found(world: &mut World, config: &mut Config, parties: &[Party]) -> Result<Founding, String> {
    let before = world.n_locations();
    let markets = world.geo.market.clone();
    for party in parties {
        let settling = world.settling.as_mut().expect("there are sites");
        let waste = match party.to {
            Goal::Site(number) => {
                let at = settling.sites.iter().position(|s| s.number == number).expect("an empty site");
                let site = settling.sites.remove(at);
                add_to_map(config, &site);
                settling.settled.push(number);
                site.land
            }
            Goal::Town(number) => {
                let at = settling.towns.iter().position(|s| s.number == number).expect("an empty site");
                new_towns::add_to_map(config, &settling.towns.remove(at));
                settling.settled.push(number);
                0.0
            }
            Goal::Village(_) => continue,
        };
        settling.waste.push(waste);
        for looked_at in [&mut settling.on_hire, &mut settling.on_fresh_land, &mut settling.living] {
            looked_at.push(0.0);
        }
    }
    if config.villages.len() > before {
        // (each new place hangs on the end of a path, so nobody's way to
        // anywhere else changes)
        world.geo = geography::build(config)?;
        world.lacking = crafts::lacking(config, &world.geo);
        world.supply = crafts::supply_lines(config, &world.geo, &world.lacking);
        (before..config.villages.len()).for_each(|v| world.add_place(&config.villages[v], config));
    }
    let n = world.n_locations();
    let mut founding = Founding { villages: Vec::new(), left: vec![0.0; n], arrived: vec![0.0; n] };
    let mut next = before;
    for party in parties {
        let (place, again) = match party.to {
            Goal::Site(_) | Goal::Town(_) => {
                next += 1;
                (next - 1, false)
            }
            Goal::Village(v) => (v, true),
        };
        let (people, trade) = if let Goal::Town(_) = party.to {
            let (people, villages) = new_towns::open(world, party, place, &markets, &mut founding.left, config);
            (people, Some(villages))
        } else {
            (settle(world, party, place, &mut founding.left, config), None)
        };
        founding.arrived[place] += people;
        if place >= world.settling.as_ref().expect("there are sites").first {
            world.dues.founded[place] = Some(world.month);
        }
        let outlay = pay_settlers(world, place, &party.paid);
        let families = party.families.len();
        founding.villages.push(Founded { place, families, people, from: party.from, again, trade, outlay });
    }
    Ok(founding)
}

/// What the lords lay out for a new place (`paid`, each from his purse) pays
/// the families who have come to it, who build it. Returns coins.
fn pay_settlers(world: &mut World, place: usize, paid: &[(usize, f64)]) -> f64 {
    let outlay: f64 = paid.iter().map(|&(_, coins)| coins).sum();
    if outlay > 0.0 {
        paid.iter().for_each(|&(v, coins)| world.lord.purse[v] -= coins);
        let hh = &mut world.households;
        let size = households::sizes(&world.population, hh.len());
        let builders: Vec<usize> =
            (0..hh.len()).filter(|&h| hh.location[h] as usize == place && size[h] > 0.0).collect();
        builders.iter().for_each(|&h| hh.money[h] += outlay / builders.len() as f64);
        world.dues.flows.laid_out += outlay;
    }
    outlay
}

/// Families in a new home.
pub struct Moved {
    pub people: f64,
    /// The new household of each old one.
    homes: HashMap<usize, usize>,
}

/// The `families` move into `place` with their coins and stores. Each takes
/// up the job that `work` gives it by the one it had, how many they are and
/// where they lived; nobody without one starts to work. Counts them in
/// `left` where they lived.
pub fn move_in(
    world: &mut World,
    families: &[usize],
    place: usize,
    left: &mut [f64],
    mut work: impl FnMut(i16, f64, usize) -> i16,
) -> Moved {
    let hh = &mut world.households;
    let mut homes: HashMap<usize, usize> = HashMap::new();
    for &h in families {
        let new = hh.add(place as u32);
        if let Some(minds) = &mut hh.minds {
            minds.copy(h, new);
        }
        for held in [&mut hh.money, &mut hh.grain] {
            held[new] = std::mem::take(&mut held[h]);
        }
        homes.insert(h, new);
    }
    // (kin who came along are still kin)
    for (&old, &new) in &homes {
        let kin = hh.kin[old];
        hh.kin[new] = if kin >= 0 { homes.get(&(kin as usize)).map_or(-1, |&k| k as i32) } else { -1 };
    }
    let pop = &mut world.population;
    let mut people = 0.0;
    for i in 0..pop.len() {
        let Some(&new) = homes.get(&(pop.household[i] as usize)) else {
            continue;
        };
        let (count, home) = (pop.count[i] as f64, pop.location[i] as usize);
        left[home] += count;
        people += count;
        pop.household[i] = new as u32;
        pop.location[i] = place as u32;
        if pop.job[i] != NO_JOB {
            pop.job[i] = work(pop.job[i], count, home);
        }
    }
    Moved { people, homes }
}

/// A party moves into an empty place, with all it holds, and takes up its
/// land. Counts them in `left` where they lived; returns how many they are.
fn settle(world: &mut World, party: &Party, place: usize, left: &mut [f64], config: &Config) -> f64 {
    let farming = config.farming();
    let nb = config.businesses.len();
    let people_before = rules::people_by_location(&world.population, world.n_locations());
    let farmers_before = rules::by_location(&world.population, world.n_locations(), |i| {
        if world.population.job[i] == farming as i16 {
            world.population.count[i] as f64
        } else {
            0.0
        }
    });
    let mut farmers = 0.0;
    let Moved { people, homes } = move_in(world, &party.families, place, left, |_, count, _| {
        // They have come to farm, whatever they did before.
        farmers += count;
        farming as i16
    });
    let animals = &mut world.households.animals;
    homes.iter().for_each(|(&old, &new)| animals[new] = std::mem::take(&mut animals[old]));

    // They work, trade and are paid as where most of them come from, and
    // bring the tools of so many farmers.
    let from = party.from;
    let share = div_or(people, people_before[from], 0.0);
    world.start_like(place, from, share);
    let tools = world.tools.get(from, farming);
    let brought = tools * div_or(farmers, farmers_before[from], 0.0).min(1.0);
    world.tools.set(from, farming, tools - brought);
    *world.tools.at(place, farming) += brought;
    for b in (0..nb).filter(|&b| world.lacking[place][b]) {
        world.skill.set(place, b, 0.0);
    }

    // The first fields; or the fields of those who died out.
    let settling = world.settling.as_mut().expect("there are sites");
    let first = (config.settling.first_fields * party.families.len() as f64).min(settling.waste[place]);
    settling.waste[place] -= first;
    world.land[place] += first;
    let mut fields = first;
    let hh = &mut world.households;
    for h in 0..hh.len() {
        if hh.location[h] as usize == place {
            fields += std::mem::take(&mut hh.land[h]);
        }
    }
    let each = fields / party.families.len() as f64;
    homes.values().for_each(|&new| hh.land[new] = each);
    people
}

/// A month's clearing: the `farmers` of each place with waste left bring
/// more of it under the plough. It goes to the families there with less
/// land for each worker than the rest, by their workers. Returns plots.
pub fn clear(world: &mut World, farmers: &[f64], config: &Config) -> f64 {
    let Some(settling) = &world.settling else {
        return 0.0;
    };
    let n = world.n_locations();
    let plots: Vec<f64> =
        (0..n).map(|v| (config.settling.clearing / 12.0 * farmers[v]).min(settling.waste[v])).collect();
    if plots.iter().all(|&p| p <= 0.0) {
        return 0.0;
    }
    let hands = grown_workers(world, config);
    let held = world.households.by_place(n, |h| if hands[h] > 0.0 { world.households.land[h] } else { 0.0 });
    let at_work = world.households.by_place(n, |h| hands[h]);
    let hh = &world.households;
    let takes: Vec<f64> = (0..hh.len())
        .map(|h| {
            let v = hh.location[h] as usize;
            let short = hh.land[h] * at_work[v] <= held[v] * hands[h] * (1.0 + 1e-9);
            if plots[v] > 0.0 && short {
                hands[h]
            } else {
                0.0
            }
        })
        .collect();
    let taking = hh.by_place(n, |h| takes[h]);
    let mut cleared = 0.0;
    for h in 0..takes.len() {
        let v = world.households.location[h] as usize;
        if takes[h] > 0.0 {
            world.households.land[h] += plots[v] * takes[h] / taking[v];
        }
    }
    let settling = world.settling.as_mut().expect("there are sites");
    for v in (0..n).filter(|&v| taking[v] > 0.0) {
        world.land[v] += plots[v];
        settling.waste[v] -= plots[v];
        cleared += plots[v];
    }
    cleared
}

/// The woods of a new place, before anyone cuts them: what they hold, and
/// what they would in balance with the people its land will feed.
pub fn woods_of(land: f64, place: usize, geo: &Geography, config: &Config) -> (f64, f64) {
    let people = land / geo.arable[place] * config.environment.people_per_plot;
    let (capacity, in_balance) = environment::size_woods(&[people], config, Some(&[geo.woods[place]]));
    (capacity[0], in_balance[0])
}

/// The villages (or market `towns`) founded since the start that anyone
/// lives in, and their `people`.
pub fn new_places(world: &World, people: &[f64], towns: bool) -> (i64, f64) {
    let first = world.settling.as_ref().map_or(people.len(), |s| s.first);
    let lived_in = (first..people.len()).filter(|&v| world.geo.town[v] == towns && people[v] > 0.0);
    lived_in.fold((0, 0.0), |(places, all), v| (places + 1, all + people[v]))
}
