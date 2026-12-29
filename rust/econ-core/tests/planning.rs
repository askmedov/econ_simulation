//! Fewer births: couples who plan stop at the children they want
//! (`planning.rs`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::metrics::MonthRecord;
use econ_core::planning::{still_wanting, who_plan, Plans};
use econ_core::population::{Population, NO_JOB};
use econ_core::rng::Rng;
use econ_core::rules::{self, Mothers};
use econ_core::starts;
use econ_core::Simulation;

fn region(name: &str) -> Config {
    Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap()
}

/// Families of one place from their members' ages: a wife and her husband,
/// then whoever else is at home, unmarried.
fn families(ages: &[&[i32]]) -> Population {
    let members: Vec<(usize, usize, i32)> =
        ages.iter().enumerate().flat_map(|(f, a)| a.iter().enumerate().map(move |(i, &age)| (f, i, age))).collect();
    let n = members.len();
    Population {
        count: vec![1; n],
        age_months: members.iter().map(|m| m.2 * 12).collect(),
        female: members.iter().map(|m| m.1 != 1).collect(),
        health: vec![100.0; n],
        skill: vec![1.0; n],
        location: vec![0; n],
        household: members.iter().map(|m| m.0 as u32).collect(),
        job: vec![NO_JOB; n],
        married: members.iter().map(|m| m.1 < 2).collect(),
        couple: members.iter().map(|m| if m.1 < 2 { m.0 as i32 } else { -1 }).collect(),
    }
}

#[test]
fn couples_plan_where_they_read_and_new_ways_are_welcome() {
    let cfg = default_config().planning;
    let share = who_plan(&[0.05, 0.9, 0.9, 0.0], &[0.2, 0.9, 0.1, 1.0], &cfg);
    assert!(share[0] < 0.02, "hardly any in 1300: {share:?}");
    assert!(share[1] > 0.7 && share[2] < 0.15 && share[3] == 0.0, "{share:?}");
}

#[test]
fn a_couple_who_plan_want_no_more_once_enough_of_their_children_live() {
    let cfg = default_config().planning;
    let wanting: Vec<f64> = (0..6).map(|c| still_wanting(c as f64, 28, &cfg)).collect();
    assert_eq!(wanting[..2], [1.0, 1.0], "nobody stops at one");
    assert!((wanting[2] - 0.5 * (1.0 + cfg.slip)).abs() < 1e-12, "half stop at two: {wanting:?}");
    assert!(wanting[3..].iter().all(|w| (w - cfg.slip).abs() < 1e-12), "and the rest at three: {wanting:?}");
    // past `done_by` one is enough, but a couple without children still hope
    assert!((still_wanting(1.0, cfg.done_by, &cfg) - cfg.slip).abs() < 1e-12);
    assert_eq!(still_wanting(0.0, cfg.done_by, &cfg), 1.0);
}

#[test]
fn a_couple_who_lose_a_child_try_again() {
    let config = default_config();
    let people = families(&[&[30, 33, 1, 4, 6], &[30, 33, 1, 4], &[30, 33, 1], &[30, 33]]);
    let plans = Plans::new(&people, 4, vec![1.0], &config);
    let chance: Vec<f64> = (0..4).map(|f| plans.chance(f, 0, 30)).collect();
    assert!(chance[0] < chance[1] && chance[1] < chance[2] && chance[2] == chance[3], "{chance:?}");
    // where nobody plans it makes no difference
    let nobody = Plans::new(&people, 4, vec![0.0], &config);
    assert!((0..4).all(|f| nobody.chance(f, 0, 30) == 1.0));
}

#[test]
fn a_wife_s_brothers_and_her_mother_in_law_are_not_her_children() {
    let config = default_config();
    let people = families(&[&[22, 25, 1, 16, 19, 60]]);
    let plans = Plans::new(&people, 1, vec![1.0], &config);
    assert_eq!(plans.children(0, 22), 1.0);
    assert_eq!(plans.children(0, 40), 3.0, "but they might be an older wife's");
}

#[test]
fn births_among_planners_go_to_families_with_few_children() {
    let mut config = default_config();
    config.demography.annual_birth_chance = 1.0;
    let mut born = [0usize; 2];
    let mut mothers = Mothers::default();
    for seed in 0..40 {
        let mut people = families(&vec![&[28, 30, 2, 4, 6, 8][..]; 50]);
        let few = families(&vec![&[28, 30][..]; 50]);
        for (planners, count) in [(&mut people, 0), (&mut few.clone(), 1)] {
            let plans = Plans::new(planners, 50, vec![1.0], &config);
            let mut rng = Rng::named(seed, "test");
            let babies = rules::births(planners, &[1.0], Some(&plans), &config, &mut rng, 1, &mut mothers);
            born[count] += babies[0] as usize;
        }
    }
    let part = born[0] as f64 / born[1] as f64;
    assert!((part - config.planning.slip).abs() < 0.08, "{born:?}");
}

#[test]
fn a_woman_s_children_are_counted_over_the_ages_she_can_have_them() {
    // twelve months at one birth in 48 a month from 20 to 29: 2.5 children
    let month = Mothers {
        women: vec![48.0; 25],
        births: (0..25).map(|age| if (4..14).contains(&age) { 1.0 } else { 0.0 }).collect(),
    };
    let year = vec![month; 12];
    assert!((Mothers::children_a_woman(year.iter()) - 2.5).abs() < 1e-12);
}

#[test]
fn off_nobody_plans() {
    let mut config = region("region20");
    config.planning.enabled = false;
    config.months = 6;
    let mut sim = Simulation::new(config).unwrap();
    sim.run();
    assert!(sim.records.iter().all(|r| r.couples_who_plan == 0.0 && r.children_a_woman > 4.0));
}

/// A measure's mean over the last ten years of a run.
fn lately(sim: &Simulation, of: impl Fn(&MonthRecord) -> f64) -> f64 {
    let last = &sim.records[sim.records.len() - 120..];
    last.iter().map(of).sum::<f64>() / 120.0
}

#[test]
fn as_people_learn_to_read_births_fall_and_from_1300_they_hardly_do() {
    let run = |start: Option<&str>, planning: bool| {
        let mut config = region("region20");
        if let Some(name) = start {
            config = starts::apply(&config, &starts::find(name).unwrap()).unwrap();
        }
        config.planning.enabled = planning;
        config.months = 40 * 12;
        let mut sim = Simulation::new(config).unwrap();
        for month in 0..sim.config.months {
            sim.step();
            if month % 12 == 0 {
                assert_eq!(broken_invariants(&sim.world), Vec::<String>::new());
            }
        }
        sim
    };
    let runs = [(Some("enlightened"), true), (Some("enlightened"), false), (None, true)];
    let sims: Vec<Simulation> = std::thread::scope(|s| {
        let all: Vec<_> = runs.iter().map(|&(start, planning)| s.spawn(move || run(start, planning))).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let births = |sim: &Simulation| 12_000.0 * lately(sim, |r| r.births as f64) / lately(sim, |r| r.population as f64);
    let children = |sim: &Simulation| lately(sim, |r| r.children_a_woman);
    let (open, old_ways, in_1300) = (&sims[0], &sims[1], &sims[2]);
    assert!(births(open) < 0.93 * births(old_ways), "{} against {}", births(open), births(old_ways));
    assert!(children(open) < children(old_ways) - 0.4, "{} against {}", children(open), children(old_ways));
    assert!(lately(in_1300, |r| r.couples_who_plan) < 0.08);
    assert!(children(in_1300) > 5.0, "{}", children(in_1300));
}
