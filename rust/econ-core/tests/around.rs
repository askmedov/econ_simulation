//! The country around a region, and whom it can send (`around.rs`).

use econ_core::around::{who_come, Around};
use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::geography::{self, Geography};
use econ_core::Simulation;

fn region(name: &str) -> Config {
    Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap()
}

/// The country around a region as a run starts, with the region's people and
/// geography.
fn around(config: &Config) -> (Option<Around>, f64, Geography) {
    let geo = geography::build(config).unwrap();
    let people: Vec<f64> = config.villages.iter().map(|v| v.population as f64).collect();
    let land: Vec<f64> = config.villages.iter().map(|v| v.land).collect();
    (Around::start(&people, &land, &geo, config), people.iter().sum(), geo)
}

/// People who came to the region from beyond it, and who left for beyond, a month each.
fn came_and_left(sim: &Simulation) -> Vec<(f64, f64)> {
    sim.records
        .iter()
        .map(|r| ((r.immigrants - r.moved_within) as f64, (r.emigrants - r.moved_within) as f64))
        .collect()
}

#[test]
fn nothing_limits_who_comes_to_a_village_on_no_map_or_with_the_limit_off() {
    assert!(Simulation::new(default_config()).unwrap().world.around.is_none());
    let mut config = region("region20");
    config.around.enabled = false;
    config.months = 12;
    let mut sim = Simulation::new(config).unwrap();
    sim.run();
    assert!(sim.world.around.is_none());
    assert!(sim.records.iter().all(|r| r.people_around == 0.0));
}

#[test]
fn a_bigger_region_has_more_people_around_it_but_fewer_for_each_of_its_own() {
    let (small, small_own, _) = around(&region("region20"));
    let (big, big_own, _) = around(&region("region100k"));
    let (small, big) = (small.unwrap(), big.unwrap());
    assert!(big.people > small.people);
    assert!(big.people / big_own < small.people / small_own);
    // Its land, like the region's, feeds about the people it has.
    assert!((0.8..1.25).contains(&(big.room / big.people)), "{big:?}");
    let mut near = region("region100k");
    near.around.reach_km = 10.0;
    assert!(around(&near).0.unwrap().people < big.people / 3.0, "a shorter reach takes in fewer");
}

#[test]
fn a_few_called_for_nearly_all_come_and_however_many_never_more_than_would_set_out() {
    assert!(who_come(1.0, 100.0) > 0.99);
    assert!(who_come(100.0, 100.0) < 70.0);
    assert!((0..12).all(|k| who_come(10f64.powi(k), 100.0) <= 100.0));
    assert_eq!(who_come(50.0, 0.0), 0.0);
}

#[test]
fn as_the_country_around_empties_fewer_set_out_and_those_left_live_better() {
    let config = region("region100k");
    let full = around(&config).0.unwrap();
    let half = Around { people: full.people / 2.0, ..full.clone() };
    assert!(half.most(&config) < full.most(&config));
    assert!(half.appeal(&config) > 1.1 * full.appeal(&config));
    // Its own births fill it again, slowly, and no further than its land feeds.
    let mut around = half.clone();
    for _ in 0..12 {
        around.month(0.0, 0.0, &config);
    }
    assert!(around.people > half.people && around.people < half.people * (1.0 + config.around.refill));
    for _ in 0..12 * 2000 {
        around.month(0.0, 0.0, &config);
    }
    assert!((around.people / around.room - 1.0).abs() < 0.01, "{around:?}");
}

#[test]
fn those_who_come_are_gone_from_the_country_around_and_those_who_leave_join_it() {
    let mut config = region("region20");
    config.months = 60;
    config.around.refill = 0.0; // (so that nothing else moves it)
    let mut sim = Simulation::new(config).unwrap();
    let start = sim.world.around.as_ref().unwrap().people;
    sim.run();
    let moved: f64 = came_and_left(&sim).iter().map(|(came, left)| left - came).sum();
    let end = sim.world.around.as_ref().unwrap().people;
    assert!((end - (start + moved)).abs() < 1e-6 * start, "{start} and {moved} make {end}");
    assert_eq!(sim.records.last().unwrap().people_around, end);
    assert_eq!(broken_invariants(&sim.world), Vec::<String>::new());
}

#[test]
fn a_region_everyone_wants_to_move_to_draws_no_more_than_the_country_around_can_send() {
    let mut config = region("region20");
    config.months = 120;
    config.migration.arrive_rate = 100.0; // (twenty times as many as usual care to come)
    config.around.setting_out = 0.0002; // (and few who would leave home for it)
    let mut endless = config.clone();
    endless.around.enabled = false;
    let run = |config: Config| {
        let mut sim = Simulation::new(config).unwrap();
        sim.run();
        sim
    };
    let (sim, endless) = rayon::join(|| run(config), || run(endless));
    let came = |sim: &Simulation| came_and_left(sim).iter().map(|(came, _)| came).sum::<f64>();
    let start = around(&sim.config).0.unwrap().people;
    let most = sim.config.around.setting_out * start * 10.0;
    assert!(came(&sim) < 1.1 * most, "{} came, and {most} would set out", came(&sim));
    assert!(came(&endless) > 1.5 * came(&sim), "{} against {}", came(&endless), came(&sim));
}
