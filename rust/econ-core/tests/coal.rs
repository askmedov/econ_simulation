//! Coal, another fuel for when the woods run short (`coal.rs`).

use econ_core::checks::broken_invariants;
use econ_core::coal::with_coal;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::crafts::with_crafts;
use econ_core::economy::{self, Needs};
use econ_core::grid::{Grid, Grid3};
use econ_core::starts;
use econ_core::Simulation;

fn region(name: &str) -> Config {
    Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap()
}

fn started(config: Config) -> Simulation {
    Simulation::new(config).unwrap()
}

/// A trade by name, its place among the businesses.
fn trade(sim: &Simulation, name: &str) -> usize {
    sim.config.businesses.iter().position(|b| b.name == name).unwrap()
}

/// `months` of coal costing `coal` a unit everywhere against firewood at 1,
/// with every place at `technique` and coal in plenty, from no coal fires.
/// Returns the share of homes and of each trade's fires on coal in place 0.
fn turned(sim: &mut Simulation, coal: f64, technique: f64, months: usize) -> (f64, Vec<f64>) {
    let config = sim.config.clone();
    let (n, nb, np) = (config.villages.len(), config.businesses.len(), config.products.len());
    let mut prices = Grid::new(n, np, 1.0);
    let mut c = sim.world.coal.clone().unwrap();
    prices.set_column(c.product, &vec![coal; n]);
    c.homes = vec![0.0; n];
    c.fires = Grid::zeros(n, nb);
    let mut supplies = Grid3::zeros(n, nb, np);
    supplies.data.iter_mut().for_each(|s| *s = 1e9);
    let level = vec![technique; n];
    for _ in 0..months {
        c.month(&vec![0.0; n], &prices, &level, &supplies, &Grid::new(n, nb, 1.0), &config);
    }
    (c.homes[0], c.burning.row(0).to_vec())
}

#[test]
fn coal_is_dug_only_where_a_region_with_towns_has_a_seam_and_adding_it_twice_adds_nothing() {
    assert_eq!(with_coal(&default_config()), default_config(), "a village alone has none");
    let config = region("region100k");
    let c = with_crafts(&config);
    assert!(c.businesses.iter().any(|b| b.name == "collieries") && c.products.iter().any(|p| p.name == "coal"));
    assert_eq!(with_crafts(&c), c);
    let mut seamless = config.clone();
    seamless.villages.iter_mut().for_each(|v| v.resources.retain(|r| r != "coal"));
    assert!(started(seamless).world.coal.is_none());
    let mut off = config;
    off.coal.enabled = false;
    off.months = 6;
    let mut sim = started(off);
    sim.run();
    assert!(sim.world.coal.is_none());
    assert!(sim.records.iter().all(|r| r.coal_dug == 0.0 && r.heat_from_coal == 0.0));
}

#[test]
fn a_trade_turns_to_coal_once_it_knows_how_and_the_more_the_cheaper_coal_is() {
    let mut sim = started(region("region20"));
    let (smiths, iron) = (trade(&sim, "smithing"), trade(&sim, "ironworks"));
    let farming = sim.config.farming();
    let years = 30 * 12;
    let (_, in_1300) = turned(&mut sim, 0.5, 1.0, years);
    assert!(in_1300[smiths] > 0.9, "smiths have always burned it: {}", in_1300[smiths]);
    assert_eq!(in_1300[iron], 0.0, "iron can't be smelted with it yet");
    assert_eq!(in_1300[farming], 0.0, "farms have no fires");
    assert!(turned(&mut sim, 0.5, 2.0, years).1[iron] > 0.9, "coked, it can");
    let even = turned(&mut sim, 1.0, 1.0, years).1[smiths];
    assert!((even - 0.5).abs() < 0.01, "as dear as wood, half of them burn it: {even}");
    assert!(turned(&mut sim, 2.0, 1.0, years).1[smiths] < 0.05);
    assert!(turned(&mut sim, 0.5, 1.0, 12).1[smiths] < 0.5, "fires are not rebuilt in a year");
}

#[test]
fn homes_turn_to_coal_only_with_chimneys_and_where_it_is_much_cheaper_than_wood() {
    let mut sim = started(region("region20"));
    let century = 100 * 12;
    let chimneys = sim.config.coal.chimneys;
    assert_eq!(turned(&mut sim, 0.1, chimneys - 0.1, century).0, 0.0, "a coal fire on an open hearth chokes the house");
    assert!(turned(&mut sim, 0.2, chimneys, century).0 > 0.9);
    assert!(turned(&mut sim, 0.8, chimneys, century).0 < 0.05, "for a little saving nobody bears the smoke");
    let (homes, fires) = turned(&mut sim, 0.2, chimneys, 10 * 12);
    assert!(homes < fires[trade(&sim, "smithing")], "houses are rebuilt more slowly than forges");
}

#[test]
fn a_trade_short_of_coal_burns_wood_for_the_rest_and_its_heat_adds_up() {
    let mut sim = started(region("region20"));
    let smiths = trade(&sim, "smithing");
    let config = sim.config.clone();
    let (n, nb) = (config.villages.len(), config.businesses.len());
    let coal = sim.world.coal.as_mut().unwrap();
    coal.fires = Grid::new(n, nb, 0.8);
    coal.burning = Grid::new(n, nb, 0.3);
    let usual = economy::input_needs(&config);
    let wood = config.product_for("heating");
    let (now, to_buy) = (coal.needs(&usual, false), coal.needs(&usual, true));
    let forge = usual.get(smiths, wood);
    assert!((now.at(0).get(smiths, coal.product) - 0.3 * forge).abs() < 1e-12);
    assert!((now.at(0).get(smiths, wood) - 0.7 * forge).abs() < 1e-12);
    assert!((to_buy.at(0).get(smiths, coal.product) - 0.8 * forge).abs() < 1e-12, "they buy for all their coal fires");
    // Iron ore's needs don't change with the fire.
    let iron = config.product_index("iron");
    assert_eq!(now.at(0).get(smiths, iron), usual.get(smiths, iron));
    // With no coal in hand next month's fires all burn wood.
    let world = &sim.world;
    let mut c = world.coal.clone().unwrap();
    let nothing = Grid3::zeros(n, nb, config.products.len());
    let level = vec![1.0; n];
    c.month(&vec![0.0; n], &world.prices, &level, &nothing, &Grid::new(n, nb, 1.0), &config);
    assert_eq!(c.burning.get(0, smiths), 0.0);
    assert!(c.fires.get(0, smiths) > 0.7, "though they stay built for it");
}

#[test]
fn needs_that_are_the_same_everywhere_price_goods_as_before() {
    let config = with_crafts(&region("region20"));
    let (n, np) = (config.villages.len(), config.products.len());
    let mut prices = Grid::new(n, np, 1.0);
    prices.data.iter_mut().enumerate().for_each(|(i, p)| *p = 0.3 + 0.01 * i as f64);
    let usual = economy::input_needs(&config);
    let same = economy::cost_of(&prices, &Needs::everywhere(usual.clone()));
    assert_eq!(same, economy::supplies_cost(&prices, &config));
    assert_eq!(same, economy::cost_of(&prices, &Needs::by_place(usual.clone(), vec![usual; n])));
}

#[test]
fn the_deeper_the_pits_the_less_a_day_in_them_brings_up() {
    let mut sim = started(region("region20"));
    let config = sim.config.clone();
    let coal = sim.world.coal.as_mut().unwrap();
    let pit = config.villages.iter().position(|v| v.resources.contains(&"coal".to_string())).unwrap();
    assert!(coal.depth(&config).iter().all(|&d| d == 1.0));
    coal.dug[pit] = config.coal.easy_coal * config.villages[pit].land * 3.0;
    let depth = coal.depth(&config);
    assert!((depth[pit] - 0.25f64.powf(config.coal.depth_exponent)).abs() < 1e-12, "{}", depth[pit]);
    assert_eq!(depth.iter().filter(|&&d| d != 1.0).count(), 1);
}

#[test]
fn coal_is_dug_at_the_pits_burned_across_the_region_and_every_invariant_holds() {
    let start = starts::find("era-1650").unwrap();
    let mut config = starts::apply(&region("region100"), &start).unwrap();
    config.months = 36;
    let mut sim = started(config);
    for _ in 0..36 {
        sim.step();
        assert_eq!(broken_invariants(&sim.world), Vec::<String>::new());
    }
    let coal = sim.world.coal.as_ref().unwrap();
    for (v, place) in sim.config.villages.iter().enumerate() {
        assert_eq!(coal.dug[v] > 0.0, place.resources.contains(&"coal".to_string()), "{}", place.name);
    }
    let dug: f64 = sim.records.iter().map(|r| r.coal_dug).sum();
    assert!((dug - coal.dug.iter().sum::<f64>()).abs() < 1e-6 * dug);
    assert!(sim.records.iter().all(|r| (0.0..1.0).contains(&r.heat_from_coal)));
    assert!(sim.records.last().unwrap().heat_from_coal > 0.02);
    let smiths = trade(&sim, "smithing");
    let burning = (0..sim.config.villages.len()).filter(|&v| coal.burning.get(v, smiths) > 0.1).count();
    assert!(burning > 10, "smiths burn it in {burning} places");
}

/// A measure's mean over the last `months` of a run.
fn lately(sim: &Simulation, months: usize, of: impl Fn(&econ_core::metrics::MonthRecord) -> f64) -> f64 {
    let last = &sim.records[sim.records.len() - months..];
    last.iter().map(of).sum::<f64>() / months as f64
}

fn ran(config: Config) -> Simulation {
    let mut sim = started(config);
    sim.run();
    sim
}

#[test]
fn in_a_growing_region_coal_spares_the_woods_and_pay_buys_more() {
    let start = starts::find("era-1750").unwrap();
    let mut with = starts::apply(&region("region20"), &start).unwrap();
    with.months = 40 * 12;
    // (a village more or less can decide whether so small a region comes
    // through a dearth with its coins, which moves pay more than coal does)
    with.settling.enabled = false;
    let mut without = with.clone();
    without.coal.enabled = false;
    let (with, without) = rayon::join(|| ran(with), || ran(without));
    let woods = |sim: &Simulation| sim.records.last().unwrap().woods;
    assert!(woods(&with) > 3.0 * woods(&without), "{} against {}", woods(&with), woods(&without));
    let heat = lately(&with, 120, |r| r.heat_from_coal);
    assert!((0.3..0.8).contains(&heat), "coal gives {heat} of the heat");
    let pay = |sim: &Simulation| lately(sim, 120, |r| r.real_wage);
    // (by 9% to 28% over six seeds, and more where people die as in 1300:
    // part of what coal brings feeds more people on the same land)
    assert!(pay(&with) > 1.05 * pay(&without), "{} against {}", pay(&with), pay(&without));
}

#[test]
fn where_the_woods_are_thin_firewood_costs_the_longer_work_it_takes() {
    let mut thin = region("region20");
    thin.months = 36;
    thin.environment.initial_woods = 0.2;
    let mut unpriced = thin.clone();
    unpriced.environment.thin_woods_cost = false;
    let (priced, unpriced) = rayon::join(|| ran(thin), || ran(unpriced));
    let firewood =
        |sim: &Simulation| lately(sim, 24, |r| r.prices.iter().find(|(name, _)| name == "firewood").unwrap().1);
    assert!(firewood(&priced) > 1.4 * firewood(&unpriced), "{} against {}", firewood(&priced), firewood(&unpriced));
}
