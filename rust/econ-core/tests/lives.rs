//! Longer lives: deaths that fall as people get richer (`lives.rs`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::lives::{self, Lives};
use econ_core::metrics::MonthRecord;
use econ_core::rules::{self, MortalityTable, OLDEST};
use econ_core::starts;
use econ_core::Simulation;

fn region(name: &str) -> Config {
    Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap()
}

/// The burden of disease against 1300's on one family of a place that has
/// lived `times` as well as in 1300 for `years`, where `literacy` read.
fn burden(times: f64, years: usize, literacy: f64, config: &Config) -> f64 {
    let read = [literacy];
    let mut lives = Lives::start(&read, config).unwrap();
    let living = [times * config.lives.living_in_1300];
    for _ in 0..12 * years {
        lives.month(&living, config);
    }
    lives.on_families(&[1.0], &[0], &living, &read, config)[0]
}

/// Life expectancy at birth when disease lies this heavily on everyone.
fn years_of_life(burden: f64, config: &Config) -> f64 {
    let (table, share) = (MortalityTable::new(config), lives::disease_share(config));
    let people = vec![1.0; OLDEST + 1];
    let dying: Vec<f64> = (0..=OLDEST).map(|a| table.rate(a as i32) * (1.0 - share[a] * (1.0 - burden))).collect();
    econ_core::metrics::life_table(&people, &dying, |a| table.rate(a as i32)).0
}

#[test]
fn living_as_in_1300_leaves_disease_as_it_was_and_living_worse_brings_more() {
    let config = default_config();
    assert!((burden(1.0, 100, 0.05, &config) - 1.0).abs() < 1e-12);
    assert!((burden(1.0, 100, 1.0, &config) - 1.0).abs() < 1e-12, "reading alone feeds and houses nobody");
    assert!(burden(0.3, 100, 0.05, &config) > 1.05);
}

#[test]
fn the_better_people_live_and_the_more_of_them_read_the_less_disease_there_is() {
    let config = default_config();
    let by_living: Vec<f64> = [1.0, 2.0, 4.0, 8.0, 16.0].iter().map(|&t| burden(t, 100, 0.5, &config)).collect();
    assert!(by_living.windows(2).all(|w| w[1] < w[0]), "{by_living:?}");
    let by_reading: Vec<f64> = [0.0, 0.3, 0.6, 1.0].iter().map(|&l| burden(8.0, 100, l, &config)).collect();
    assert!(by_reading.windows(2).all(|w| w[1] < w[0]), "{by_reading:?}");
    // however rich they are, some disease is left
    assert!(burden(1e9, 300, 1.0, &config) > 1.0 - config.lives.most - 1e-6);
}

#[test]
fn a_family_s_house_does_its_part_at_once_and_the_place_s_wells_and_drains_take_a_generation() {
    let config = default_config();
    let (soon, later, settled) =
        (burden(8.0, 1, 1.0, &config), burden(8.0, 20, 1.0, &config), burden(8.0, 200, 1.0, &config));
    assert!(soon < 0.75 && settled < later && later < soon, "{soon} {later} {settled}");
    // half of it is the family's own living, once the works are up
    assert!(((1.0 - settled) / (1.0 - soon) - 2.0).abs() < 0.1, "{soon} {settled}");
}

#[test]
fn england_s_life_expectancy_comes_out_near_its_historians_figures() {
    let config = default_config();
    // about 25 years in 1300; 35 to 38 around 1750, half reading and living
    // some four times as well, with cleaner water; 41 to 47 from 1870 to 1900
    assert!((years_of_life(1.0, &config) - 25.0).abs() < 1.0);
    let mut later = config.clone();
    later.technology.disease_burden = 0.3;
    let in_1750 = years_of_life(burden(4.0, 100, 0.5, &later), &later);
    assert!((32.0..38.0).contains(&in_1750), "{in_1750}");
    later.technology.disease_burden = 0.2;
    let by_1900 = years_of_life(burden(12.0, 100, 0.95, &later), &later);
    assert!((41.0..50.0).contains(&by_1900), "{by_1900}");
}

#[test]
fn few_hands_many_children_and_nothing_owned_make_a_family_live_poorly() {
    let config = default_config();
    // two in each family but the last, a widow with four children
    let (size, home) = ([2.0, 2.0, 2.0, 5.0], [0, 0, 0, 0]);
    let (pay, wealth) = ([10.0, 10.0, 10.0, 5.0], [0.0, 100.0, 300.0, 0.0]);
    let buys = lives::pay_buys(&size, &home, &pay, &[2.0]);
    assert!((buys[0] - 35.0 / 11.0 / 2.0).abs() < 1e-12);
    let living = lives::family_living(&size, &home, &pay, &wealth, &buys, &config);
    assert!(living[3] < living[0] && living[0] < living[1] && living[1] < living[2], "{living:?}");
    // shared out, it is what there was
    let shared: f64 = size.iter().zip(&living).map(|(s, l)| s * l).sum();
    assert!((shared - 11.0 * buys[0]).abs() < 1e-9);
    // and the quarters are told by it
    let quarter = lives::quarters_by_living(&[1.0; 4], &living);
    assert_eq!(quarter, [1, 1, 2, 0]);
}

#[test]
fn less_disease_spares_children_most_and_hunger_kills_as_before() {
    let mut config = default_config();
    config.months = 1;
    let sim = Simulation::new(config.clone()).unwrap();
    let mut people = sim.world.population.clone();
    let (n, families) = (sim.world.n_locations(), sim.world.households.len());
    let ones = vec![1.0; n];
    let usual = rules::death_chance(&people, &ones, None, &config, None);
    let as_in_1300 = rules::death_chance(&people, &ones, Some(&vec![1.0; families]), &config, None);
    let half = rules::death_chance(&people, &ones, Some(&vec![0.5; families]), &config, None);
    let left = |from: i32, to: i32| {
        let of = |c: &[f64]| -> f64 {
            (0..people.len()).filter(|&i| (from..to).contains(&people.age_years(i))).map(|i| c[i]).sum()
        };
        of(&half) / of(&usual)
    };
    assert_eq!(usual, as_in_1300);
    assert!(left(1, 5) < 0.6 && left(1, 5) < left(20, 40) && left(20, 40) < left(65, 90));
    assert!(left(65, 90) > 0.8);
    // the starving die of hunger whatever they once had
    people.health.iter_mut().for_each(|h| *h = 0.0);
    let starving = rules::death_chance(&people, &ones, Some(&vec![0.0; families]), &config, None);
    assert!(starving.iter().all(|&c| c > config.health.max_extra_mortality));
}

#[test]
fn off_people_die_as_in_1300_however_they_live() {
    let mut config = region("region20");
    config.lives.enabled = false;
    config.months = 12;
    let mut sim = Simulation::new(config).unwrap();
    sim.run();
    assert!(sim.world.lives.is_none());
    assert!(sim.records.iter().all(|r| (r.disease - 1.0).abs() < 1e-12));
}

/// A measure's mean over the last ten years of a run.
fn lately(sim: &Simulation, of: impl Fn(&MonthRecord) -> f64) -> f64 {
    let last = &sim.records[sim.records.len() - 120..];
    last.iter().map(of).sum::<f64>() / 120.0
}

#[test]
fn as_a_region_grows_rich_its_people_die_less_and_live_longer_and_every_invariant_holds() {
    let start = starts::find("era-1750").unwrap();
    let mut with = starts::apply(&region("region20"), &start).unwrap();
    with.months = 40 * 12;
    let mut without = with.clone();
    without.lives.enabled = false;
    let run = |config: Config| {
        let mut sim = Simulation::new(config).unwrap();
        for month in 0..sim.config.months {
            sim.step();
            if month % 12 == 0 {
                assert_eq!(broken_invariants(&sim.world), Vec::<String>::new());
            }
        }
        sim
    };
    let (with, without) = rayon::join(|| run(with), || run(without));
    let deaths = |sim: &Simulation| lately(sim, |r| r.deaths as f64) / lately(sim, |r| r.population as f64);
    assert!(deaths(&with) < 0.85 * deaths(&without), "{} against {}", deaths(&with), deaths(&without));
    let life = |sim: &Simulation| lately(sim, |r| r.life_expectancy);
    assert!(life(&with) > life(&without) + 5.0, "{} against {}", life(&with), life(&without));
    assert!(lately(&with, |r| r.disease) < 0.7);
    assert!(lately(&with, |r| r.life_expectancy_rich) > lately(&with, |r| r.life_expectancy_poor));
}
