//! New market towns where the country fills up (`new_towns.rs`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::finance::Lenders;
use econ_core::geography::{self, Geography};
use econ_core::grid::Grid;
use econ_core::new_towns::{self, opening_chance};
use econ_core::population::NO_JOB;
use econ_core::rng::RandomStreams;
use econ_core::rules;
use econ_core::settling::{self, Party, Settling};
use econ_core::starts;
use econ_core::technology;
use econ_core::world::World;
use econ_core::Simulation;

fn region(name: &str, months: i64) -> Config {
    let mut config = Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap();
    config.months = months;
    config
}

/// The region of 100 villages where a town is founded as soon as it would
/// serve a third of what a town usually does, by whoever has little land or
/// a craft; and nobody founds a village.
fn eager(months: i64) -> Config {
    eager_in("region100", months)
}

fn eager_in(name: &str, months: i64) -> Config {
    let mut config = region(name, months);
    config.settling.enabled = false;
    config.new_towns.opening = 1e6;
    config.new_towns.serves = 0.33;
    config.new_towns.stake_months = 0.0;
    config
}

fn sites(config: &Config) -> Settling {
    Settling::start(config, &geography::build(config).unwrap()).expect("a map with towns")
}

/// `sim`'s world just before the month its towns are founded, and the
/// parties who would set out.
fn about_to_leave(config: &Config) -> (Simulation, Vec<Party>) {
    let mut sim = Simulation::new(config.clone()).unwrap();
    while sim.world.month_of_year() != 10 || sim.world.month < 9 {
        sim.step();
    }
    let parties = new_towns::parties(&sim.world, &sim.config, &RandomStreams::new(7), &[]);
    (sim, parties)
}

fn country(geo: &Geography) -> impl Iterator<Item = usize> + '_ {
    (0..geo.x.len()).filter(|&v| !geo.town[v])
}

#[test]
fn a_map_has_the_same_sites_for_towns_in_every_run_each_a_days_trade_from_the_rest() {
    for name in ["region100", "region100k"] {
        let config = region(name, 0);
        let geo = geography::build(&config).unwrap();
        let there = sites(&config);
        let mut other = config.clone();
        other.seed += 1;
        assert_eq!(there.towns, sites(&other).towns);
        assert!(!there.towns.is_empty(), "{name}");
        let mut towns: Vec<usize> = (0..geo.x.len()).filter(|&v| geo.town[v]).collect();
        for (k, site) in there.towns.iter().enumerate() {
            assert_eq!((site.town, site.number), (k, there.sites.len() + k));
            assert!(!geo.town[site.beside]);
            assert!(towns.iter().all(|&t| geo.distance(site.beside, t) >= config.new_towns.apart_km), "{name}");
            let way = (geo.x[site.beside] - site.x).hypot(geo.y[site.beside] - site.y);
            assert!((way - 1.0).abs() < 0.02, "beside its village: {way} km");
            towns.push(site.beside);
        }
        // they are listed after the villages', under names of their own
        let places = settling::with_sites(&config).unwrap().villages;
        assert_eq!(places.len(), geo.x.len() + there.all);
        assert_eq!(places.last().unwrap().name, format!("Newmarket {}", there.towns.len()));
        assert_eq!((places.last().unwrap().kind.as_str(), places.last().unwrap().population), ("town", 0));
    }
}

#[test]
fn a_town_is_founded_only_where_enough_people_would_trade_there_and_the_sooner_the_more_they_are() {
    let cfg = &default_config().new_towns;
    assert_eq!(opening_chance(0.99 * cfg.serves, cfg), 0.0);
    let (enough, twice) = (opening_chance(cfg.serves, cfg), opening_chance(2.0 * cfg.serves, cfg));
    assert!(enough > 0.0 && twice > 1.9 * enough && twice < 1.0, "{enough} {twice}");
    // At the start a town serves as many people as it ever did: nobody founds one.
    let mut config = region("region100", 0);
    config.new_towns.opening = 1e6;
    let (sim, parties) = about_to_leave(&config);
    assert!(parties.is_empty(), "{} parties", parties.len());
    // Where a third of that is enough, somebody does.
    let (_, parties) = about_to_leave(&eager(0));
    assert!(!parties.is_empty());
    let served = sim.world.settling.as_ref().unwrap().usually_served;
    let people: f64 = config.villages.iter().filter(|v| v.kind == "village").map(|v| v.population as f64).sum();
    let towns = config.villages.iter().filter(|v| v.kind == "town").count() as f64;
    assert!((served * towns / people - 1.0).abs() < 0.15, "{served} against {}", people / towns);
}

/// What there is of everything that can be counted, in the whole region.
fn totals(world: &World) -> Vec<f64> {
    let hh = &world.households;
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    vec![
        world.population.count.iter().map(|&c| c as f64).sum(),
        world.money(), // (what the lords lay out comes from their purses)
        sum(&hh.grain) + sum(&world.dealers_grain),
        sum(&hh.animals),
        sum(&hh.land),
        world.tools.sum(),
        world.supplies.data.iter().sum(),
        sum(&world.arrivals),
    ]
}

#[test]
fn craftsmen_and_families_with_little_land_open_a_town_with_what_they_have() {
    let (mut sim, parties) = about_to_leave(&eager(0));
    let mut config = (*sim.config).clone(); // (with every trade)
    let farming = config.farming() as i16;
    let before = totals(&sim.world);
    let had = rules::people_by_location(&sim.world.population, sim.world.n_locations());
    let old_market = sim.world.geo.market.clone();
    for party in &parties {
        assert_eq!(party.families.len(), config.new_towns.party as usize);
        assert!(party.families.iter().all(|&h| sim.world.households.debt[h] <= 0.0));
    }
    let founding = settling::found(&mut sim.world, &mut config, &parties).unwrap();
    let world = &sim.world;
    // nothing is made or lost, but land and animals change hands at home
    for (k, (now, then)) in totals(world).iter().zip(&before).enumerate() {
        assert!((now - then).abs() <= 1e-9 * then.abs().max(1.0), "total {k}: {then} became {now}");
    }
    let people = rules::people_by_location(&world.population, world.n_locations());
    let gone: f64 = (0..had.len()).map(|v| had[v] - people[v]).sum();
    assert_eq!(gone, founding.left.iter().sum::<f64>());
    for f in &founding.villages {
        let geo = &world.geo;
        assert!(f.place >= had.len() && geo.town[f.place] && people[f.place] == f.people);
        assert_eq!(world.land[f.place], 0.0);
        assert!((0..world.population.len())
            .filter(|&i| world.population.location[i] as usize == f.place)
            .all(|i| world.population.job[i] == NO_JOB || world.population.job[i] != farming));
        // it is the nearest market for villages that went elsewhere before
        let trade: Vec<usize> = country(geo).filter(|&v| geo.market[v] == f.place as i64).collect();
        assert_eq!(Some(trade.len()), f.trade);
        assert!(!trade.is_empty());
        for v in trade {
            let (town, way) = geo.went_to[v].expect("it went to another town");
            assert_eq!(town as i64, old_market[v]);
            assert!(geo.transport[v] < way);
        }
        // and the dealers who bought their grain have come with coins to do it
        assert!(world.dealers_cash[f.place] > 0.0 && world.arrivals[f.place] > 0.0);
    }
    assert!(broken_invariants(&sim.world).is_empty(), "{:?}", broken_invariants(&sim.world));
}

#[test]
fn the_lenders_who_served_its_villages_follow_them_to_a_new_town() {
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    let (mut sim, parties) = about_to_leave(&eager(0));
    // (say it was they who lent all that neighbours did, so that every
    // village owes them something)
    for h in 0..sim.world.households.len() {
        let lent = std::mem::take(&mut sim.world.households.lent[h]);
        sim.world.lenders.claims[sim.world.households.location[h] as usize] += lent;
    }
    let before = sim.world.lenders.clone();
    let owed_to = |lenders: &Lenders, t: usize| -> f64 {
        (0..lenders.town.len()).filter(|&v| lenders.town[v] == t as i64).map(|v| lenders.claims[v]).sum()
    };
    let founded = |follow: bool| {
        let (mut world, mut config) = (sim.world.clone(), (*sim.config).clone());
        config.new_towns.lenders = follow;
        let founding = settling::found(&mut world, &mut config, &parties).unwrap();
        assert!(broken_invariants(&world).is_empty(), "{:?}", broken_invariants(&world));
        (world, founding.villages)
    };
    let (world, towns) = founded(true);
    let (geo, lenders) = (&world.geo, &world.lenders);
    let old = before.town.len();
    // Everyone's lenders are those of the nearest town now; and what they are
    // owed in each place, and the land they hold there, is what it was.
    assert_eq!(lenders.town, geo.market);
    assert_eq!(lenders.claims[..old], before.claims[..]);
    assert_eq!(lenders.land[..old], before.land[..]);
    // They bring coins, and the richest founders put in more.
    let put_in = sum(&lenders.cash) - sum(&before.cash);
    assert!(put_in > 0.0);
    assert!((sum(&lenders.capital) - sum(&before.capital) - put_in).abs() < 1e-6 * put_in);
    let brought: f64 = (0..old).map(|t| before.cash[t] - lenders.cash[t]).sum();
    assert!(brought > put_in, "{brought} followed the trade, {put_in} is the founders'");
    assert!(towns.iter().all(|f| lenders.cash[f.place] > 0.0 && owed_to(lenders, f.place) > 0.0));
    // The old towns' own families are lent to as before, and the lenders who
    // stay are as rich for the business they keep.
    for t in (0..old).filter(|&t| geo.town[t]) {
        let own = |l: &Lenders| (l.cash[t] + owed_to(l, t)) / l.capital[t];
        assert!((own(lenders) / own(&before) - 1.0).abs() < 1e-9, "{} against {}", own(lenders), own(&before));
    }
    // Or they stay, and lend from where they were.
    let (world, towns) = founded(false);
    assert_eq!(world.lenders.town[..old], before.town[..]);
    assert_eq!(world.lenders.cash[..old], before.cash[..]);
    for f in &towns {
        assert_eq!(world.lenders.town[f.place], world.geo.went_to[f.place].unwrap().0 as i64);
        assert_eq!(world.lenders.cash[f.place], 0.0);
    }
}

#[test]
fn a_village_founded_later_borrows_from_the_new_town_beside_it() {
    let (mut sim, parties) = about_to_leave(&eager(0));
    let mut config = (*sim.config).clone();
    settling::found(&mut sim.world, &mut config, &parties).unwrap();
    let old = sim.world.lenders.town.len();
    config.settling.enabled = true;
    config.settling.opening = 1e6;
    config.settling.stake_months = 0.0;
    config.settling.better = 0.0;
    config.environment.people_per_plot *= 0.8;
    let villages = settling::parties(&sim.world, &config, &RandomStreams::new(7));
    settling::found(&mut sim.world, &mut config, &villages).unwrap();
    let world = &sim.world;
    let beside: Vec<usize> = (old..world.n_locations()).filter(|&v| world.geo.went_to[v].is_some()).collect();
    assert!(!beside.is_empty());
    for v in beside {
        assert_eq!(world.lenders.town[v], world.geo.market[v]);
    }
}

#[test]
fn a_new_town_takes_no_way_from_anyone_to_news_or_goods() {
    // (with ten towns, each has more neighbours than it keeps routes to)
    let (mut sim, parties) = about_to_leave(&eager_in("region100k", 0));
    let mut config = (*sim.config).clone();
    let (was, supply) = (sim.world.geo.clone(), sim.world.supply.clone());
    let old = was.x.len();
    settling::found(&mut sim.world, &mut config, &parties).unwrap();
    let geo = &sim.world.geo;
    // Whatever place finds a better way, whoever saw it before still does.
    for finder in 0..old {
        let level = |geo: &Geography| {
            let mut technique = Grid::new(geo.x.len(), 1, 1.0);
            technique.set(finder, 0, 2.0);
            technology::best_known(&technique, geo, 1.0)
        };
        let (before, after) = (level(&was), level(geo));
        assert!((0..old).all(|v| after.get(v, 0) >= before.get(v, 0)), "news from place {finder} is lost");
    }
    // What is brought in comes at no more than it did.
    let mut nearer = 0;
    for (then, now) in supply.iter().zip(&sim.world.supply) {
        if let (Some(then), Some(now)) = (then, now) {
            assert!((0..old).all(|v| now.way[v] <= then.way[v] * (1.0 + 1e-12)));
            nearer += (old..geo.x.len()).filter(|&v| now.way[v].is_finite()).count();
        }
    }
    assert!(nearer > 0, "and it reaches the new towns");
}

#[test]
fn villages_and_towns_founded_in_the_same_autumn_all_find_their_place() {
    let mut both = eager(0);
    both.settling.enabled = true;
    both.settling.opening = 1e6;
    both.settling.stake_months = 0.0;
    both.settling.better = 0.0;
    both.environment.people_per_plot *= 0.8;
    both.dues.enabled = false; // (the lords can't pay for them all at once)
    let (mut sim, towns) = about_to_leave(&both);
    let mut config = (*sim.config).clone();
    let mut parties = settling::parties(&sim.world, &config, &RandomStreams::new(7));
    let villages = parties.len();
    // (nobody sets out for a village and a town at once)
    let towns = new_towns::parties(&sim.world, &config, &RandomStreams::new(7), &parties).into_iter().take(towns.len());
    parties.extend(towns);
    assert!(villages > 0 && parties.len() > villages);
    let mut seen = std::collections::HashSet::new();
    assert!(parties.iter().flat_map(|party| &party.families).all(|&h| seen.insert(h)));
    let before = totals(&sim.world);
    let founding = settling::found(&mut sim.world, &mut config, &parties).unwrap();
    let world = &sim.world;
    for (k, founded) in founding.villages.iter().enumerate() {
        assert_eq!(founded.trade.is_some(), k >= villages);
        assert_eq!(world.geo.town[founded.place], k >= villages);
        let lends = world.lenders.town[founded.place];
        assert_eq!(lends, world.geo.market[founded.place], "who lends in {}", world.names[founded.place]);
    }
    assert!((totals(world)[1] - before[1]).abs() < 1e-9 * before[1], "no coin is lost");
    assert!(broken_invariants(world).is_empty(), "{:?}", broken_invariants(world));
}

#[test]
fn a_run_is_the_same_until_its_first_new_town_and_sound_after() {
    let config = eager(30);
    let mut without = Simulation::new(starts::apply(&config, &starts::find("no-new-towns").unwrap()).unwrap()).unwrap();
    without.run();
    let mut sim = Simulation::new(config).unwrap();
    let mut trades = false;
    for month in 0..30 {
        sim.step();
        assert!(broken_invariants(&sim.world).is_empty(), "month {}: {:?}", month + 1, broken_invariants(&sim.world));
        let record = &sim.records[month];
        if record.new_towns == 0 {
            assert_eq!(*record, without.records[month]);
        } else {
            trades |= country(&sim.world.geo).any(|v| sim.world.geo.market[v] >= 102);
        }
    }
    assert_eq!(without.records.last().unwrap().new_towns, 0);
    let last = sim.records.last().unwrap();
    assert!(last.new_towns > 0 && last.new_town_people > 0.0 && last.new_villages == 0, "{}", last.new_towns);
    assert!(trades);
    let told = sim.chronicle.entries.iter().find(|e| e.kind == "founded").expect("a founding is told");
    assert!(told.what.contains("market town, Newmarket") && told.what.contains("trade there"), "{}", told.what);
    assert!(told.places[0].place.starts_with("Newmarket") && told.places[0].what.contains("60 families"));
}

#[test]
fn a_region_keeps_its_towns_when_nobody_may_found_one() {
    let off = |config: &Config| starts::apply(config, &starts::find("no-new-towns").unwrap()).unwrap();
    let config = off(&eager(0));
    assert_eq!(settling::with_sites(&config).unwrap().villages.len(), config.villages.len());
    // (sites for villages keep their numbers with it and without)
    let config = region("region100", 0);
    assert_eq!(sites(&config).sites, sites(&off(&config)).sites);
    assert!(sites(&off(&config)).towns.is_empty());
}
