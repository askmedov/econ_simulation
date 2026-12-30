//! New market towns where the country fills up (Python's `NewTownsConfig`).
//!
//! A region starts with one market town for so many country people. As the
//! country fills, new villages and all (see `settling`), more people live far
//! from a market than one town can well serve. Then a lord lays out plots and
//! a market place beside a village there, for the rents and tolls (see
//! `dues`), and craftsmen, families with little land, grain dealers and
//! moneylenders come to live by its trade. From then on it is a market town
//! like any other: the villages it is the nearest market for trade there, and
//! people move in from the country.
//!
//! The sites are found from the map alone, as those for new villages are,
//! and listed after them, so every run on a map has the same ones under the
//! same names.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::config::{Config, NewTownsConfig, VillageConfig};
use crate::dues::Venture;
use crate::environment;
use crate::geography::{self, Geography};
use crate::grid::div_or;
use crate::households;
use crate::market;
use crate::population::NO_JOB;
use crate::rng::RandomStreams;
use crate::rules;
use crate::settling::{self, Goal, Party, Settling};
use crate::world::World;

/// How far from its village a new town is laid out, in km.
const BESIDE_KM: f64 = 1.0;

/// A village beside which a market town could stand.
#[derive(Clone, Debug, PartialEq)]
pub struct TownSite {
    /// Its number among all the map's sites, after those for villages.
    pub number: usize,
    /// Its number among those for towns, by which it is named.
    pub town: usize,
    pub x: f64,
    pub y: f64,
    pub beside: usize,
    pub terrain: String,
}

impl TownSite {
    /// The site as a place of the map, with nobody in it.
    fn as_town(&self) -> VillageConfig {
        VillageConfig {
            name: format!("Newmarket {}", self.town + 1),
            population: 0,
            land: 0.0,
            initial_food_months: 0.0,
            x: self.x,
            y: self.y,
            terrain: self.terrain.clone(),
            kind: "town".into(),
            border: false,
            stronghold: false,
            resources: Vec::new(),
        }
    }
}

/// The ways between places, to find whom a town would be the nearest market for.
struct Ways {
    to: Vec<Vec<(usize, f64)>>,
    /// Per place: the way to its nearest market town, by cost.
    now: Vec<f64>,
}

impl Ways {
    fn of(config: &Config) -> Result<Ways, String> {
        let n = config.villages.len();
        let (a, b, cost, _) = geography::legs(config)?;
        let towns: Vec<usize> = (0..n).filter(|&v| config.villages[v].kind == "town").collect();
        let (now, _) = geography::cheapest(n, &a, &b, &cost, &towns);
        let mut to: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        for k in 0..a.len() {
            to[a[k]].push((b[k], cost[k]));
            to[b[k]].push((a[k], cost[k]));
        }
        Ok(Ways { to, now })
    }

    /// The places a town beside `village` would be nearer to than any there
    /// is, with the way from it: `path` is the way to the village.
    fn nearer(&self, village: usize, path: f64) -> Vec<(usize, f64)> {
        let mut best: HashMap<usize, f64> = HashMap::from([(village, path)]);
        let mut queue = BinaryHeap::from([(Reverse(Cost(path)), Reverse(village))]);
        let mut found = Vec::new();
        while let Some((Reverse(Cost(so_far)), Reverse(place))) = queue.pop() {
            // (whoever lies beyond a place with a nearer market has one too)
            if so_far > best[&place] || so_far >= self.now[place] {
                continue;
            }
            found.push((place, so_far));
            for &(other, leg) in &self.to[place] {
                if so_far + leg < *best.get(&other).unwrap_or(&f64::INFINITY) {
                    best.insert(other, so_far + leg);
                    queue.push((Reverse(Cost(so_far + leg)), Reverse(other)));
                }
            }
        }
        found
    }

    /// A town opens that is nearer to these.
    fn open(&mut self, nearer: &[(usize, f64)]) {
        nearer.iter().for_each(|&(v, way)| self.now[v] = way);
    }
}

/// A cost that can be ordered (never NaN here).
#[derive(Clone, Copy, PartialEq)]
struct Cost(f64);
impl Eq for Cost {}
impl Ord for Cost {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}
impl PartialOrd for Cost {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The way from a village to a town laid out beside it, on the same ground.
fn path_to(config: &Config, terrain: &str) -> f64 {
    let carriage = config.map.terrain_index(terrain).map_or(1.0, |t| config.map.terrains[t].carriage);
    BESIDE_KM * config.map.road_per_km * carriage
}

/// The people each place's land feeds at the usual density.
fn usual_people(config: &Config, geo: &Geography) -> Vec<f64> {
    let land: Vec<f64> = config.villages.iter().map(|v| v.land).collect();
    geo.usual_land(&land).iter().map(|l| l * config.environment.people_per_plot).collect()
}

/// The country people a market town of the region serves on average, where
/// the land holds its usual number of people.
pub fn usually_served(config: &Config, geo: &Geography) -> f64 {
    let country: f64 = usual_people(config, geo).iter().zip(&geo.town).filter(|(_, &town)| !town).map(|(p, _)| p).sum();
    country / geo.town.iter().filter(|&&t| t).count().max(1) as f64
}

/// The sites for towns on the map of `config`: each beside the village
/// where a town would be the nearest market for the most land of any left,
/// far enough from all the rest. `with_villages` is the map with every site
/// for a village settled: new villages count too.
pub fn sites(config: &Config, with_villages: &Config) -> Result<Vec<TownSite>, String> {
    let apart = config.new_towns.apart_km;
    let old = config.villages.len();
    let geo = geography::build(with_villages)?;
    let feeds = usual_people(with_villages, &geo);
    let mut ways = Ways::of(with_villages)?;
    let mut towns: Vec<usize> = (0..old).filter(|&v| geo.town[v]).collect();
    let far_enough = |v: usize, towns: &[usize]| towns.iter().all(|&t| geo.distance(v, t) >= apart);
    let nearer = |ways: &Ways, v: usize| ways.nearer(v, path_to(config, &config.villages[v].terrain));
    // (in thousandths of a person, so that they can be put in order)
    let served = |nearer: &[(usize, f64)]| (nearer.iter().map(|&(v, _)| feeds[v]).sum::<f64>() * 1000.0).round() as i64;
    let mut open: BinaryHeap<(i64, Reverse<usize>)> = (0..old)
        .filter(|&v| !geo.town[v] && far_enough(v, &towns))
        .map(|v| (served(&nearer(&ways, v)), Reverse(v)))
        .collect();
    let mut sites = Vec::new();
    while let Some((was, Reverse(v))) = open.pop() {
        if !far_enough(v, &towns) {
            continue;
        }
        let theirs = nearer(&ways, v);
        let now = served(&theirs);
        if now < was {
            // (a town that may stand nearer by now serves some of them)
            open.push((now, Reverse(v)));
            continue;
        }
        if now <= 0 {
            break;
        }
        ways.open(&theirs);
        towns.push(v);
        let (x, y) = beside(v, &geo);
        sites.push(TownSite {
            number: with_villages.villages.len() - old + sites.len(),
            town: sites.len(),
            x,
            y,
            beside: v,
            terrain: config.villages[v].terrain.clone(),
        });
    }
    Ok(sites)
}

/// Where a town beside `village` has most room, as far from other places as can be.
fn beside(village: usize, geo: &Geography) -> (f64, f64) {
    let point = |k: usize| {
        let angle = k as f64 * std::f64::consts::FRAC_PI_8;
        let decimals = |km: f64| (km * 100.0).round() / 100.0;
        (decimals(geo.x[village] + BESIDE_KM * angle.cos()), decimals(geo.y[village] + BESIDE_KM * angle.sin()))
    };
    let room = |(x, y): (f64, f64)| {
        (0..geo.x.len())
            .filter(|&v| v != village)
            .map(|v| (geo.x[v] - x).hypot(geo.y[v] - y))
            .fold(f64::INFINITY, f64::min)
    };
    let best = (0..16).fold(0, |best, k| if room(point(k)) > room(point(best)) + 1e-9 { k } else { best });
    point(best)
}

/// Per place of `config`'s map: the towns nobody lives in at the start that
/// would be a nearer market for it than the one it has then, the nearest
/// first (a town is its own).
pub fn nearer_towns(config: &Config) -> Result<Vec<Vec<usize>>, String> {
    let n = config.villages.len();
    let (a, b, cost, _) = geography::legs(config)?;
    let (first, _) = geography::carriage(config, |v| v.population > 0)?;
    let mut nearer: Vec<Vec<(f64, usize)>> = vec![Vec::new(); n];
    for t in (0..n).filter(|&t| config.villages[t].kind == "town" && config.villages[t].population == 0) {
        let (way, _) = geography::cheapest(n, &a, &b, &cost, &[t]);
        for v in (0..n).filter(|&v| config.map.handling + way[v] < first[v]) {
            nearer[v].push((way[v], t));
        }
    }
    let nearest_first = |mut towns: Vec<(f64, usize)>| {
        towns.sort_by(|a, b| a.0.total_cmp(&b.0));
        towns.into_iter().map(|(_, t)| t).collect()
    };
    Ok(nearer.into_iter().map(nearest_first).collect())
}

/// `site` becomes a place of `config`'s map, on a path from its village.
pub fn add_to_map(config: &mut Config, site: &TownSite) {
    config.map.roads.push((site.beside, config.villages.len()));
    config.villages.push(site.as_town());
}

/// The chance that someone founds a town this year where it would serve so
/// many people (1: as many as a town usually does): none until there are
/// enough, then the likelier the more there are.
pub fn opening_chance(served: f64, cfg: &NewTownsConfig) -> f64 {
    if served < cfg.serves {
        return 0.0;
    }
    1.0 - (-cfg.opening * div_or(served, cfg.serves, 1.0)).exp()
}

/// Who sets out this year to live in a new town, and where. Each site has
/// its own luck each year (see `settling::parties`). `gone`: families who
/// have already set out for a new village.
pub fn parties(world: &World, config: &Config, streams: &RandomStreams, gone: &[Party]) -> Vec<Party> {
    let cfg = &config.new_towns;
    let Some(settling) = world.settling.as_ref().filter(|s| cfg.enabled && !s.towns.is_empty()) else {
        return Vec::new();
    };
    let geo = &world.geo;
    let n = world.n_locations();
    let people = rules::people_by_location(&world.population, n);
    let mut ways = Ways::of(config).expect("a sound map");
    let mut ready: Option<Vec<bool>> = None; // (looked for only once a town is to be founded)
    let mut purses = world.lord.purse.clone();
    gone.iter().flat_map(|party| &party.paid).for_each(|&(v, coins)| purses[v] -= coins);
    let mut parties = Vec::new();
    for site in &settling.towns {
        let theirs = ways.nearer(site.beside, path_to(config, &site.terrain));
        let country: Vec<usize> = theirs.iter().map(|&(v, _)| v).filter(|&v| !geo.town[v]).collect();
        let served = div_or(country.iter().map(|&v| people[v]).sum(), settling.usually_served, 0.0);
        let rng = &mut streams.apart("new towns", site.number, world.month);
        if rng.random() >= opening_chance(served, cfg) {
            continue;
        }
        let mut from_here = vec![false; n];
        for &v in &country {
            from_here[v] = true;
            if geo.market[v] >= 0 {
                from_here[geo.market[v] as usize] = true;
            }
        }
        let ready = ready.get_or_insert_with(|| {
            let mut ready = who_would_go(world, settling, config);
            gone.iter().flat_map(|party| &party.families).for_each(|&h| ready[h] = false);
            ready
        });
        let lords: Vec<bool> = (0..n).map(|v| from_here[v] && !geo.town[v]).collect();
        let Some(paid) = venture(world, &country, config).laid_out(&mut purses, &lords, config) else {
            continue;
        };
        let party = settling::drawn(ready, &from_here, (site.x, site.y), cfg.party, world, config, rng);
        let Some((families, from)) = party else {
            paid.iter().for_each(|&(v, coins)| purses[v] += coins); // (nobody to pay)
            continue;
        };
        ways.open(&theirs);
        parties.push(Party { to: Goal::Town(site.number), families, from, paid });
    }
    parties
}

/// What a town for the villages `country` is to a lord: he reckons that it
/// will grow to as many people for each of theirs as the region's towns
/// have, and that the grain they send to market will come to it.
pub fn venture(world: &World, country: &[usize], config: &Config) -> Venture {
    let geo = &world.geo;
    let n = world.n_locations();
    let people = rules::people_by_location(&world.population, n);
    let all = |towns: bool| (0..n).filter(|&v| geo.town[v] == towns).map(|v| people[v]).sum::<f64>();
    let theirs: f64 = country.iter().map(|&v| people[v]).sum();
    let sizes = households::sizes(&world.population, world.households.len());
    let families = sizes.iter().filter(|&&s| s > 0.0).count() as f64;
    let townsfolk = theirs * div_or(all(true), all(false), 0.0);
    let homes = div_or(townsfolk * families, people.iter().sum(), 0.0);
    let wage = div_or(country.iter().map(|&v| people[v] * world.wage_level[v]).sum(), theirs, 0.0);
    let price = world.food_price();
    Venture {
        families: config.new_towns.party as f64,
        wage,
        rents: config.dues.burgage_rent * wage * homes,
        tolls: config.dues.toll * country.iter().map(|&v| 12.0 * world.sends[v] * price[v]).sum::<f64>(),
    }
}

/// The families who would leave for a new town.
fn who_would_go(world: &World, settling: &Settling, config: &Config) -> Vec<bool> {
    let cfg = &config.new_towns;
    let geo = &world.geo;
    let (pop, hh) = (&world.population, &world.households);
    let farming = config.farming() as i16;
    let trades = config.businesses.len() as i16;
    let in_a_craft = market::by_household(pop, hh.len(), |i| {
        ((0..trades).contains(&pop.job[i]) && pop.job[i] != farming) as u8 as f64
    });
    let size = households::sizes(pop, hh.len());
    let has = settling::stakes(world, config);
    (0..hh.len())
        .map(|h| {
            let v = hh.location[h] as usize;
            let town = geo.market[v];
            let usual_holding = size[h] / config.environment.people_per_plot * geo.arable[v];
            town >= 0
                && has[h].hands >= 2.0
                && has[h].stores >= cfg.stake_months * has[h].need
                && hh.debt[h] <= 0.0
                && (in_a_craft[h] > 0.0 || hh.land[h] < cfg.little * usual_holding)
                && settling.living[town as usize] >= settling.living[v]
        })
        .collect()
}

/// A party opens the new town `place`, and the trade of the villages it is
/// the nearest market for comes to it from the towns they traded with
/// (`markets`: each place's before it was founded), with the dealers and
/// lenders who served them. Counts them in `left`
/// where they lived; returns how many people and how many villages.
pub fn open(
    world: &mut World,
    party: &Party,
    place: usize,
    markets: &[i64],
    left: &mut [f64],
    config: &Config,
) -> (f64, usize) {
    let n = world.n_locations();
    let farming = config.farming();
    let nb = config.businesses.len();
    let people_before = rules::people_by_location(&world.population, n);

    // The villages that will trade here, by the towns they traded with, and
    // the share of each of those towns' trade in grain that goes with them.
    let coming: Vec<usize> =
        (0..markets.len()).filter(|&v| !world.geo.town[v] && world.geo.market[v] == place as i64).collect();
    let mut theirs = vec![0.0; n]; // (people, by the town they traded with)
    let mut sent = vec![0.0; n];
    for &v in coming.iter().filter(|&&v| markets[v] >= 0) {
        theirs[markets[v] as usize] += people_before[v];
        sent[markets[v] as usize] += world.sends[v];
    }
    let mut all_sent = vec![0.0; n];
    for v in (0..markets.len()).filter(|&v| !world.geo.town[v] && markets[v] >= 0) {
        all_sent[markets[v] as usize] += world.sends[v];
    }
    let old = (0..n).fold(0, |best, t| if theirs[t] > theirs[best] { t } else { best });

    // Craftsmen keep their trade, with the tools, coins and supplies they
    // work it with; the rest look for work in the town.
    let at_work = |world: &World, b: usize| {
        rules::by_location(&world.population, n, |i| {
            if world.population.job[i] == b as i16 {
                world.population.count[i] as f64
            } else {
                0.0
            }
        })
    };
    let workers: Vec<Vec<f64>> = (0..nb).map(|b| at_work(world, b)).collect();
    let mut came = vec![vec![0.0; n]; nb]; // (workers of each trade, by where they lived)
    let craft = |job: i16| (0..nb as i16).contains(&job) && job as usize != farming;
    let lacking = world.lacking[place].clone();
    let settling::Moved { people, .. } = settling::move_in(world, &party.families, place, left, |job, count, home| {
        if craft(job) && !lacking[job as usize] {
            came[job as usize][home] += count;
            job
        } else {
            NO_JOB
        }
    });

    // People trade, are paid, work and live as in the town most of its
    // villages knew.
    world.start_like(place, old, div_or(people, people_before[old], 0.0));
    for b in 0..nb {
        world.skill.set(
            place,
            b,
            if lacking[b] {
                0.0
            } else if b == farming {
                1.0
            } else {
                config.town.craft_skill
            },
        );
        for home in 0..n {
            let share = div_or(came[b][home], workers[b][home], 0.0).min(1.0);
            if share > 0.0 {
                for held in [&mut world.tools, &mut world.cash] {
                    let brought = share * held.get(home, b).max(0.0);
                    *held.at(home, b) -= brought;
                    *held.at(place, b) += brought;
                }
                for p in 0..config.products.len() {
                    let brought = share * world.supplies.get(home, b, p);
                    *world.supplies.at(home, b, p) -= brought;
                    *world.supplies.at(place, b, p) += brought;
                }
            }
        }
    }
    world.unhealthy[place] = config.town.mortality;

    // The dealers who bought these villages' grain come with the coins they
    // did it with, and as much of their grain as the town needs in store.
    let need_rows = rules::food_need(&world.population, config);
    let need = rules::by_location(&world.population, n, |i| need_rows[i]);
    let going: Vec<f64> = (0..n).map(|t| div_or(sent[t], all_sent[t], 0.0).min(1.0)).collect();
    let on_offer: f64 = (0..n).map(|t| going[t] * world.dealers_grain[t].max(0.0)).sum();
    let fetched = div_or(config.town.dealers_months * need[place], on_offer, 0.0).min(1.0);
    for t in (0..n).filter(|&t| going[t] > 0.0) {
        let coins = going[t] * world.dealers_cash[t].max(0.0);
        world.dealers_cash[t] -= coins;
        world.dealers_cash[place] += coins;
        let grain = fetched * going[t] * world.dealers_grain[t].max(0.0);
        world.dealers_grain[t] -= grain;
        world.dealers_grain[place] += grain;
        // (and what comes in from them is expected here, not there)
        world.arrivals[t] = (world.arrivals[t] - sent[t]).max(0.0);
        world.arrivals[place] += sent[t];
    }

    // And so do the lenders who served them, new villages among them.
    if config.new_towns.lenders {
        let theirs: Vec<usize> =
            (0..n).filter(|&v| !world.geo.town[v] && world.geo.market[v] == place as i64).collect();
        world.lenders.open(place, &theirs, &people_before, &mut world.households, config);
    }
    (people, coming.len())
}

/// The woods of a new town, before anyone cuts them: what they hold, and
/// what they would in balance. It has no more of its own than the towns
/// the region started with had on average.
pub fn woods_of(place: usize, geo: &Geography, config: &Config) -> (f64, f64) {
    let started: Vec<f64> = (config.villages.iter())
        .filter(|v| v.kind == "town" && v.population > 0)
        .map(|v| v.population as f64)
        .collect();
    let people = div_or(started.iter().sum(), started.len() as f64, 0.0);
    let richness = geo.woods[place] * config.town.woods;
    let (capacity, in_balance) = environment::size_woods(&[people], config, Some(&[richness]));
    (capacity[0], in_balance[0])
}
