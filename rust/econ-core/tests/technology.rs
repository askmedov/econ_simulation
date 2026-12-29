//! Better ways of working: thought up, taken up and spread (`technology.rs`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::geography::{self, Geography};
use econ_core::grid::Grid;
use econ_core::rng::{PlaceLuck, Rng};
use econ_core::starts;
use econ_core::technology::{self, Knowledge, Month};
use econ_core::Simulation;

fn region(name: &str) -> Config {
    Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap()
}

/// Two villages off any map (no market town: each sees only its own ways).
fn two_villages() -> (Config, Geography) {
    let mut config = default_config();
    let mut other = config.villages[0].clone();
    other.name = "Other".into();
    config.villages.push(other);
    let geo = geography::build(&config).unwrap();
    (config, geo)
}

/// A month in which every place has `workers` in each trade, healthy
/// children, coins for school and food enough.
struct Plain {
    workers: Grid,
    child_health: Vec<Option<f64>>,
    no: Vec<bool>,
    means: Vec<f64>,
    fed: Vec<f64>,
    care: Vec<f64>,
    burden: Vec<f64>,
}

impl Plain {
    fn new(n: usize, nb: usize, workers: f64, config: &Config) -> Plain {
        Plain {
            workers: Grid::new(n, nb, workers),
            child_health: vec![Some(100.0); n],
            no: vec![false; n],
            means: vec![config.technology.means_months; n],
            fed: vec![1.0; n],
            care: vec![0.0; n],
            burden: vec![config.technology.disease_burden; n],
        }
    }

    fn month(&self) -> Month<'_> {
        Month {
            workers: &self.workers,
            child_health: &self.child_health,
            is_town: &self.no,
            council: &self.no,
            means: &self.means,
            fed: &self.fed,
            care: &self.care,
            burden: &self.burden,
        }
    }
}

#[test]
fn with_technology_off_every_trade_keeps_its_technique_and_nobody_learns() {
    let mut config = region("city3");
    config.months = 36;
    config.technology.enabled = false;
    let mut sim = Simulation::new(config).unwrap();
    let start = sim.world.knowledge.clone();
    sim.run();
    assert!(sim.world.knowledge.technique.data.iter().all(|&t| t == sim.config.technology.initial_level));
    assert_eq!(sim.world.knowledge.literacy, start.literacy);
    assert!(sim.records.iter().all(|r| r.inventions == 0 && r.technique == 1.0));
    assert!(!sim.chronicle.entries.iter().any(|e| e.kind == "invention"));
}

#[test]
fn where_more_people_read_their_workers_find_better_ways_more_often() {
    let (mut config, geo) = two_villages();
    config.technology.invention_rate = 0.5;
    let nb = config.businesses.len();
    let plain = Plain::new(2, nb, 200.0, &config);
    let mut knowledge = Knowledge::start(2, nb, &[false, false], &plain.child_health, &config);
    let mut rng = Rng::named(1, "test");
    let mut found = [0usize; 2];
    for _ in 0..600 {
        // (place 1 reads; place 0 as in 1300)
        knowledge.literacy = vec![config.technology.village_literacy, 0.9];
        for i in technology::advance(&mut knowledge, &plain.month(), &geo, &config, &mut PlaceLuck::of_all(&mut rng)) {
            found[i.place] += 1;
        }
    }
    assert!(found[1] > 2 * found[0], "found {found:?}");
    assert!(knowledge.technique.get(1, 0) > knowledge.technique.get(0, 0));
}

#[test]
fn a_childhood_s_health_less_disease_and_the_ale_drunk_set_how_sharp_the_grown_are() {
    let config = default_config();
    let cfg = &config.technology;
    let mut knowledge = Knowledge::start(1, 1, &[false], &[Some(100.0)], &config);
    let sober = 1.0 - cfg.ale_share * cfg.ale_dulling;
    let burden = [cfg.disease_burden];
    let sharp = knowledge.sharpness(&burden, &[0.0], &config)[0];
    assert!((sharp - (1.0 - cfg.disease_burden) * sober).abs() < 1e-12);
    // healers at their full number lift part of the burden
    let cared = knowledge.sharpness(&burden, &[1.0], &config)[0];
    assert!((cared - (1.0 - cfg.disease_burden * (1.0 - cfg.healer_relief)) * sober).abs() < 1e-12);
    // a hungry childhood leaves them duller
    knowledge.childhood = vec![0.5];
    assert!((knowledge.sharpness(&burden, &[0.0], &config)[0] - 0.5 * sharp).abs() < 1e-12);
    // and clean water leaves them their wits
    let mut water = config.clone();
    water.technology.ale_share = 0.0;
    assert!(knowledge.sharpness(&burden, &[0.0], &water)[0] > knowledge.sharpness(&burden, &[0.0], &config)[0]);
}

#[test]
fn towns_councils_and_families_with_coins_to_spare_school_more_children_and_hunger_fewer() {
    let config = default_config();
    let cfg = &config.technology;
    let mut plain = Plain::new(4, 1, 10.0, &config);
    let towns = [false, true, false, false];
    let councils = [false, false, true, false];
    plain.means[3] = 4.0 * cfg.means_months; // four times the coins: twice the schooling
    let month = Month { is_town: &towns, council: &councils, ..plain.month() };
    let taught = technology::schooling(&month, &config);
    assert!((taught[0] - cfg.schooling).abs() < 1e-12);
    assert!((taught[1] - cfg.schooling * cfg.town_schooling).abs() < 1e-12);
    assert!((taught[2] - cfg.schooling * cfg.council_schooling).abs() < 1e-12);
    assert!((taught[3] - 2.0 * cfg.schooling).abs() < 1e-12);
    let hungry = [0.5; 4];
    let month = Month { fed: &hungry, ..plain.month() };
    assert!((technology::schooling(&month, &config)[0] - 0.5 * cfg.schooling).abs() < 1e-12);
}

#[test]
fn literacy_moves_toward_the_share_taught_over_a_generation_and_openness_follows_it() {
    let (mut config, geo) = two_villages();
    config.technology.schooling = 0.5;
    config.technology.invention_rate = 0.0;
    let nb = config.businesses.len();
    let plain = Plain::new(2, nb, 100.0, &config);
    let mut knowledge = Knowledge::start(2, nb, &[false, false], &plain.child_health, &config);
    let mut rng = Rng::named(1, "test");
    let generation = config.technology.generation_months as usize;
    for _ in 0..generation {
        technology::advance(&mut knowledge, &plain.month(), &geo, &config, &mut PlaceLuck::of_all(&mut rng));
    }
    // (most of the way after a generation: 1 - 1/e of it)
    let start = config.technology.village_literacy;
    let gone = (knowledge.literacy[0] - start) / (0.5 - start);
    assert!((gone - (1.0 - (-1.0f64).exp())).abs() < 0.01, "{gone}");
    assert!(knowledge.openness[0] > config.technology.openness);
}

#[test]
fn a_village_takes_up_the_best_way_its_market_area_knows_and_a_town_its_neighbours() {
    let config = region("city3");
    let geo = geography::build(&config).unwrap();
    let n = config.villages.len();
    let town_of = geo.town_of();
    let towns: Vec<usize> = (0..n).filter(|&v| geo.town[v]).collect();
    let village = (0..n).find(|&v| !geo.town[v]).unwrap();
    let mut technique = Grid::new(n, 1, 1.0);
    technique.set(village, 0, 1.5);
    let best = technology::best_known(&technique, &geo, 1.0);
    let home = town_of[village];
    for v in 0..n {
        let expected = if town_of[v] == home || v == village { 1.5 } else { 1.0 };
        if !geo.town[v] {
            assert_eq!(best.get(v, 0), expected, "village {v}");
        }
    }
    // the market town knows it, and so do the towns its roads reach
    assert_eq!(best.get(home, 0), 1.5);
    let r = &geo.routes;
    for k in 0..r.len() {
        if r.a[k] == home {
            assert_eq!(best.get(r.b[k], 0), 1.5);
        }
        if r.b[k] == home {
            assert_eq!(best.get(r.a[k], 0), 1.5);
        }
    }
    assert!(towns.len() > 1);
}

#[test]
fn the_world_s_better_ways_come_in_through_the_border_towns_and_to_a_lone_village() {
    let config = region("city3");
    let geo = geography::build(&config).unwrap();
    let n = config.villages.len();
    let best = technology::best_known(&Grid::new(n, 1, 1.0), &geo, 1.2);
    assert!(geo.border.iter().any(|&b| b));
    for (v, &border) in geo.border.iter().enumerate() {
        assert_eq!(best.get(v, 0), if border { 1.2 } else { 1.0 }, "place {v}");
    }
    // off any map, a village learns from the world through a town outside
    let (mut config, geo) = two_villages();
    config.technology.invention_rate = 0.0;
    let nb = config.businesses.len();
    let plain = Plain::new(2, nb, 100.0, &config);
    let mut knowledge = Knowledge::start(2, nb, &[false, false], &plain.child_health, &config);
    let mut rng = Rng::named(1, "test");
    for _ in 0..1200 {
        technology::advance(&mut knowledge, &plain.month(), &geo, &config, &mut PlaceLuck::of_all(&mut rng));
    }
    let world = (1.0 + config.technology.outside_growth).powf(100.0);
    assert!((knowledge.outside - world).abs() < 1e-9);
    assert!(knowledge.technique.get(0, 0) > 1.0 + 0.8 * (world - 1.0), "{}", knowledge.technique.get(0, 0));
}

#[test]
fn the_further_a_trade_has_come_the_less_a_better_way_adds() {
    let (mut config, geo) = two_villages();
    config.technology.invention_rate = 1e6; // a better way every month
    config.technology.diffusion = 0.0;
    let nb = config.businesses.len();
    let plain = Plain::new(2, nb, 1000.0, &config);
    let mut knowledge = Knowledge::start(2, nb, &[false, false], &plain.child_health, &config);
    knowledge.literacy = vec![1.0; 2];
    knowledge.openness = vec![1.0; 2];
    knowledge.technique.set(1, 0, 2.0);
    let found = technology::advance(
        &mut knowledge,
        &plain.month(),
        &geo,
        &config,
        &mut PlaceLuck::of_all(&mut Rng::named(1, "test")),
    );
    let gain = |v: usize| found.iter().find(|i| i.place == v && i.business == 0).unwrap().gain;
    // (each draw's luck differs: the bounds of half to one and a half steps)
    let step = config.technology.step;
    assert!(gain(0) >= 0.5 * step && gain(0) <= 1.5 * step);
    assert!(gain(1) >= 0.25 * step && gain(1) <= 0.75 * step);
}

#[test]
fn families_who_read_have_fewer_children() {
    let config = default_config();
    let fertility = technology::fertility(&[1.0, 1.0, 0.5], &[0.0, 1.0, 1.0], &config.technology);
    let fewer = config.technology.literate_births;
    assert_eq!(fertility, vec![1.0, fewer, 0.5 * fewer]);
}

#[test]
fn from_1300_technique_grows_slowly_and_every_person_and_coin_is_accounted_for() {
    let mut config = region("city3");
    config.months = 120;
    let mut sim = Simulation::new(config).unwrap();
    let money = sim.world.money();
    for _ in 0..sim.config.months {
        let r = sim.step();
        let broken = broken_invariants(&sim.world);
        assert!(broken.is_empty(), "month {}: {broken:?}", r.month_number);
        assert!((sim.world.money() - money).abs() <= 1e-9 * money, "month {}: coins", r.month_number);
    }
    let last = sim.records.last().unwrap();
    assert!(last.technique >= 1.0 && last.technique < 1.1, "technique {}", last.technique);
    assert!(last.literacy > 0.0 && last.literacy < 0.2);
}

#[test]
fn schools_clean_water_and_open_minds_grow_technique_far_faster_than_1300() {
    let technique = |start: Option<&str>| -> f64 {
        (1..=3)
            .map(|seed| {
                let mut config = region("city3");
                config.months = 240;
                config.seed = seed;
                if let Some(name) = start {
                    config = starts::apply(&config, &starts::find(name).unwrap()).unwrap();
                }
                let mut sim = Simulation::new(config).unwrap();
                sim.run();
                sim.records.last().unwrap().technique
            })
            .sum::<f64>()
            / 3.0
    };
    let (as_in_1300, enlightened) = (technique(None), technique(Some("enlightened")));
    assert!(enlightened - 1.0 > 3.0 * (as_in_1300 - 1.0), "{as_in_1300} against {enlightened}");
}

#[test]
fn a_later_era_starts_with_its_technique_and_its_goods_cost_less_against_the_wage() {
    let base = region("city3");
    let later = starts::apply(&base, &starts::find("era-1750").unwrap()).unwrap();
    let first = Simulation::new(base).unwrap();
    let second = Simulation::new(later.clone()).unwrap();
    assert!(second.world.knowledge.technique.data.iter().all(|&t| t == later.technology.initial_level));
    // a craft's price against the wage: what a day's work buys of it
    let craft = later.businesses.iter().position(|b| b.name == "weaving").unwrap();
    let product = later.products.iter().position(|p| p.name == later.businesses[craft].product).unwrap();
    let dear = |sim: &Simulation| sim.world.prices.get(0, product) / sim.world.wage_level[0];
    assert!(dear(&second) < dear(&first) / 1.5);
}
