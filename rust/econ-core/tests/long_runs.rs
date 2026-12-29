//! Runs of decades: pay is tied to the world beyond the region, so that
//! prices don't wander off over a long run (`towns::wage_pull`), and a village
//! alone earns coins at the world's price (`town::merchants_pay`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::geography::{self, Geography};
use econ_core::simulation::PLACE_SERIES;
use econ_core::town::merchants_pay;
use econ_core::towns::wage_pull;
use econ_core::Simulation;

fn region(name: &str) -> Config {
    Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap()
}

/// A region's geography, and each place's people as the run starts.
fn places(config: &Config) -> (Geography, Vec<f64>) {
    let geo = geography::build(config).unwrap();
    let people = config.villages.iter().map(|v| v.population as f64).collect();
    (geo, people)
}

/// The customary pay of the villages and of the towns, a mean over people.
fn pay(sim: &Simulation) -> (f64, f64) {
    let w = &sim.world;
    let series = PLACE_SERIES.iter().position(|name| *name == "population").unwrap();
    let population = sim.places[series].last().unwrap();
    let mean = |towns: bool| {
        let (mut total, mut people) = (0.0, 0.0);
        for v in (0..w.n_locations()).filter(|&v| w.geo.town[v] == towns) {
            let here = population[v];
            total += w.wage_level[v] * here;
            people += here;
        }
        total / people
    };
    (mean(false), mean(true))
}

#[test]
fn pay_is_pulled_back_where_grain_is_dearer_or_cheaper_than_carting_it_would_make_it() {
    let config = region("region20");
    let (geo, people) = places(&config);
    let n = people.len();
    let village = (0..n).find(|&v| !geo.town[v]).unwrap();
    let (level, way) = (1.6, geo.to_border[village]);
    let pull = |cost: f64| wage_pull(&vec![2.0; n], &vec![cost; n], level, &people, &geo, &config)[village];
    assert_eq!(pull(level), 0.0, "at the world's price nothing pulls");
    assert_eq!(pull(level * (1.0 + way)), 0.0, "nor as dear as grain brought in from the world");
    assert_eq!(pull(level * (1.0 - way)), 0.0, "nor as cheap as grain sent out to it");
    let slack = config.town.tie_slack;
    let (dear, dearer) = (pull(level * (1.0 + way) * (1.0 + slack / 2.0)), pull(level * (1.0 + way) * 10.0));
    assert!(-1.0 < dear && dear < 0.0, "{dear}");
    assert_eq!(dearer, -1.0, "far too dear, pay falls as fast as custom lets it");
    let (cheap, cheaper) = (pull(level * (1.0 - way) / (1.0 + slack / 2.0)), pull(level * (1.0 - way) / 10.0));
    assert!(0.0 < cheap && cheap < 1.0, "{cheap}");
    assert_eq!(cheaper, 1.0);
}

#[test]
fn a_towns_pay_is_held_to_what_its_countryside_earns() {
    let config = region("region20");
    let (geo, people) = places(&config);
    let n = people.len();
    let town = (0..n).find(|&v| geo.town[v]).unwrap();
    let pull = |paid: f64| {
        let wage: Vec<f64> = (0..n).map(|v| if geo.town[v] { paid } else { 2.0 }).collect();
        wage_pull(&wage, &vec![1.6; n], 1.6, &people, &geo, &config)[town]
    };
    let (low, high) = config.town.town_wages;
    for paid in [low * 2.0, (low + high) / 2.0 * 2.0, high * 2.0] {
        assert_eq!(pull(paid), 0.0, "{paid} is within the usual gap");
    }
    assert_eq!(pull(low * 2.0 / 3.0), 1.0, "folk would leave for the villages");
    assert_eq!(pull(high * 2.0 * 3.0), -1.0, "the countryside would come to town");
}

#[test]
fn over_forty_years_pay_and_prices_stay_near_the_worlds() {
    let mut config = region("region20");
    config.months = 40 * 12;
    let mut untied = config.clone();
    untied.town.wage_ties = false;
    let run = |config: Config| {
        let mut sim = Simulation::new(config).unwrap();
        sim.run();
        sim
    };
    let (tied, untied) = rayon::join(|| run(config), || run(untied));
    // (the last ten years, so that no one dearth decides)
    let mean = |sim: &Simulation, of: fn(&econ_core::metrics::MonthRecord) -> f64| {
        sim.records[30 * 12..].iter().map(of).sum::<f64>() / 120.0
    };
    let salt = |sim: &Simulation| {
        mean(sim, |r| r.prices.iter().find(|(name, _)| name == "salt").unwrap().1)
            / sim.records[..12].iter().map(|r| r.prices.iter().find(|(n, _)| n == "salt").unwrap().1).sum::<f64>()
            * 12.0
    };
    assert!(salt(&tied) < 3.0, "salt costs {} times what it did at the start", salt(&tied));
    assert!(salt(&untied) > 2.0 * salt(&tied), "untied, salt runs away: {}", salt(&untied));
    let grain = |sim: &Simulation| mean(sim, |r| r.food_price) / mean(sim, |r| r.town_price);
    assert!((0.5..2.0).contains(&grain(&tied)), "grain costs {} of the world's price", grain(&tied));
    let gap = |sim: &Simulation| pay(sim).1 / pay(sim).0;
    assert!((0.9..2.0).contains(&gap(&tied)), "towns pay {} times the villages", gap(&tied));
    assert!(gap(&untied) > gap(&tied), "{} untied, {} tied", gap(&untied), gap(&tied));
}

#[test]
fn merchants_pay_the_towns_price_less_the_carting_where_a_village_is_cheaper() {
    let mut config = default_config();
    let (village, town, way) = ([0.1, 1.0, 1.5, 0.1], [1.4; 4], [0.3, 0.3, 0.3, f64::INFINITY]);
    let paid = merchants_pay(&village, &town, &config, &way);
    assert!((paid[0] - 1.4 * 0.7).abs() < 1e-12, "not the village's 0.1: {paid:?}");
    assert_eq!(paid[1..], village[1..], "where grain is no cheaper than that, or no road goes, its own price");
    config.town.merchants_bid = false;
    assert_eq!(merchants_pay(&village, &town, &config, &way), village);
}

#[test]
fn a_village_drained_of_its_coins_earns_them_back_by_selling_grain() {
    let run = |bid: bool| {
        let mut config = default_config();
        config.random_events = false;
        config.months = 20 * 12;
        config.town.merchants_bid = bid;
        let mut sim = Simulation::new(config).unwrap();
        sim.world.households.money.iter_mut().for_each(|m| *m *= 0.02);
        sim.world.wage_level.iter_mut().for_each(|w| *w *= 0.1);
        sim.run();
        // coins a head after five years, and what grain costs in the second
        // ten against the town's (pay and prices follow the coins slowly)
        let r = &sim.records;
        let coins = r[59].coins_held / r[59].population as f64;
        let grain = r[120..].iter().map(|r| r.food_price / r.town_price).sum::<f64>() / 120.0;
        (coins, grain)
    };
    let (with, without) = rayon::join(|| run(true), || run(false));
    assert!(with.0 > 2.0 * without.0, "{with:?} against {without:?}");
    assert!(with.1 > 1.5 * without.1, "{with:?} against {without:?}");
}

#[test]
fn nobody_orders_less_than_nothing_in_a_village_whose_wood_comes_by_cart() {
    // (its orders for wood fell below none after twenty years or so, and
    // carters took more than it had: negative wood, then tools, then coins)
    let mut config = region("region20_seed2");
    config.random_events = false;
    let mut sim = Simulation::new(config).unwrap();
    for month in 1..=22 * 12 {
        sim.step();
        assert_eq!(broken_invariants(&sim.world), Vec::<String>::new(), "month {month}");
    }
}
