//! Run many seeds and settings and flag outcomes no real village would show
//! (the port of `scripts/sanity_check.py`, with its settings exported from
//! Python to `rust/configs/sanity.json`, and centuries of whole regions,
//! which only this engine is quick enough for).
//!
//! Three kinds of finding: impossible values (negative food, broken
//! accounting), nonsense (hunger with a full granary, a year of hunger with
//! no cause, implausible birth rates), and disasters (starvation rations, a
//! year in which 30% die), allowed in a small share of runs, more in harsh
//! settings (a setting fails when its count would be under 1% likely at
//! that share).

use std::collections::BTreeMap;

use econ_core::checks::broken_invariants;
use econ_core::config::{standard_region, Config, Standard};
use econ_core::metrics::{Cell, MonthRecord};
use econ_core::starts;
use econ_core::Simulation;
use rayon::prelude::*;
use serde_json::Value;

pub const SUITE: &str = include_str!("../../configs/sanity.json");

const IMPOSSIBLE: [&str; 6] = [
    "not-a-number value",
    "negative value",
    "ration or health out of range",
    "age groups don't add up",
    "money created or destroyed",
    "price not positive",
];
const DISASTERS: [&str; 4] = [
    "starvation rations (below 50%)",
    "deaths above 30% in a year",
    // A small village can starve out, or empty as its people move away after
    // disasters or a bad living, as thousands of medieval villages did; a
    // village of many hundreds dying out within a few years is nonsense, but
    // over a century a run of plagues and dearths empties a few of those too.
    "small village died out or was abandoned",
    "village died out after many years",
];
/// A village that lasted this many months before it died out was emptied by a
/// run of bad luck, not by a broken rule; and from then on the most a good
/// may cost rises with pay (see `dearer`).
const MANY_YEARS: i64 = 120;
/// With fewer than this share of the people it started with, a village has no
/// market: nobody makes most goods, or buys them, and their prices mean nothing.
const MARKET: f64 = 0.1;
/// Below this share of the most people it ever held, a village that grows fast
/// is filling up again: its houses and fields stand empty.
const REFILLING: f64 = 0.5;

struct Setting {
    label: String,
    config: Config,
    seeds: usize,
    /// Share of runs allowed a disaster; None: an extreme setting where only
    /// impossible values count.
    disasters_allowed: Option<f64>,
}

fn settings(full: bool) -> Result<Vec<Setting>, String> {
    let items: Vec<Value> = serde_json::from_str(SUITE).map_err(|e| e.to_string())?;
    let mut settings = items
        .into_iter()
        .map(|item| {
            Ok(Setting {
                label: item["label"].as_str().unwrap_or("").to_string(),
                seeds: item[if full { "seeds_full" } else { "seeds" }].as_u64().unwrap_or(1) as usize,
                disasters_allowed: item["disasters_allowed"].as_f64(),
                config: serde_json::from_value(item["config"].clone()).map_err(|e| e.to_string())?,
            })
        })
        .collect::<Result<Vec<Setting>, String>>()?;
    let centuries = region_centuries(&settings, full)?;
    settings.extend(centuries);
    Ok(settings)
}

/// Centuries of whole regions, as England was in 1300 and at the start that
/// grows most: what a viewer page of a hundred years shows.
fn region_centuries(settings: &[Setting], full: bool) -> Result<Vec<Setting>, String> {
    let small = settings.iter().find(|s| s.label == "region of 20 villages").ok_or("the suite has no region")?;
    let mut centuries = Vec::new();
    for (label, region, seeds) in [
        ("region of 20 villages", small.config.clone(), if full { 20 } else { 4 }),
        ("region of 100,000", standard_region(Standard::HundredThousand), if full { 2 } else { 0 }),
    ] {
        for start in [None, Some("enlightened")] {
            let mut config = match start {
                Some(start) => starts::apply(&region, &starts::find(start)?)?,
                None => region.clone(),
            };
            config.months = 1200;
            let label = format!("{label}, {}century", start.map_or(String::new(), |s| format!("{s}, ")));
            centuries.push(Setting { label, config, seeds, disasters_allowed: Some(0.5) });
        }
    }
    centuries.retain(|c| c.seeds > 0);
    Ok(centuries)
}

fn coins(r: &MonthRecord) -> f64 {
    r.savings
        + r.business_cash
        + r.treasury
        + r.dealers_cash
        + r.lenders_coins
        + r.lord_purse
        + r.state_purse
        + r.town_purse
        + r.coins_lost
}

fn is_close(a: f64, b: f64) -> bool {
    (a - b).abs() <= (1e-6 * a.abs().max(b.abs())).max(1e-6)
}

/// How much dearer than at first a good may be by `month` for pay alone: pay
/// over the last year against the first year's, if it has risen. (What takes
/// a day to make costs a day's pay, which over a century of growth comes to
/// many times what it was. A price that falls with pay is another matter: the
/// village is running out of coins.)
fn dearer(records: &[MonthRecord], month: i64) -> f64 {
    if month <= MANY_YEARS {
        return 1.0;
    }
    let pay = |months: &[MonthRecord]| months.iter().map(|r| r.wage).sum::<f64>();
    let (first, last) = (pay(&records[..12]), pay(&records[month as usize - 12..month as usize]));
    if first > 0.0 {
        (last / first).max(1.0)
    } else {
        1.0
    }
}

/// (problem, month number) for everything implausible in a finished run. In
/// an `extreme` setting (e.g. no food at all) famine is the right answer, so
/// only impossible values are flagged.
pub fn problems(sim: &Simulation, extreme: bool) -> Vec<(String, i64)> {
    let mut found = Vec::new();
    let config = &sim.config;
    let records = &sim.records;
    let start_pop: i64 = config.villages.iter().map(|v| v.population).sum();
    let one_village = config.villages.len() == 1;
    let mut flag = |name: &str, month: i64| found.push((name.to_string(), month));
    let money = records.first().map_or(0.0, coins);
    let start_prices: Vec<f64> = records.first().map_or(Vec::new(), |r| r.prices.iter().map(|(_, v)| *v).collect());
    let mut hungry_amid_plenty = 0;
    for r in records {
        let m = r.month_number;
        if r.flat().iter().any(|(_, v)| matches!(v, Cell::Float(x) if !x.is_finite())) {
            flag("not-a-number value", m);
        }
        let lowest = [
            r.population as f64,
            r.food_stock,
            r.food_eaten,
            r.food_produced,
            r.avg_health,
            r.savings,
            r.business_cash,
            r.treasury,
            r.food_reserve,
        ]
        .iter()
        .cloned()
        .fold(f64::INFINITY, f64::min);
        if lowest < 0.0 {
            flag("negative value", m);
        }
        if !is_close(coins(r), money) {
            flag("money created or destroyed", m);
        }
        if !r.prices.iter().all(|(_, p)| *p > 0.0) && r.population > 0 {
            flag("price not positive", m);
        }
        if !(0.0..=1.0 + 1e-9).contains(&r.ration) || r.avg_health > 100.0 + 1e-9 {
            flag("ration or health out of range", m);
        }
        if r.children + r.workers + r.elderly != r.population {
            flag("age groups don't add up", m);
        }
        if extreme {
            continue;
        }
        // Families own their stores, so a poor family can go short while a
        // rich one holds plenty; but the whole village going hungry amid full
        // stores means something is broken.
        if one_village && r.food_needed > 0.0 && r.ration < 0.85 && r.food_stock > 6.0 * r.food_needed {
            flag("rationing with 6+ months of food in store", m);
        }
        if r.food_needed > 0.0 && r.food_stock > 36.0 * r.food_needed {
            flag("more than 3 years of food in store", m);
        }
        if r.population >= 20 && r.ration < 0.5 {
            flag("starvation rations (below 50%)", m);
        }
        let market = r.population as f64 >= MARKET * start_pop as f64;
        let most = 20.0 * dearer(records, m);
        if market && r.prices.iter().zip(&start_prices).any(|((_, v), s)| !(s / 20.0 < *v && *v < most * s)) {
            flag("a price off by 20x", m);
        }
        let farmers = r.jobs.iter().find(|(name, _)| name == "farming").map_or(1, |(_, k)| *k);
        if r.population >= 50 && farmers == 0 {
            flag("nobody farms", m);
        }
        // Families too poor to buy food while the granary is full, for months.
        let plenty = one_village && r.food_stock > 6.0 * r.food_needed;
        hungry_amid_plenty =
            if plenty && r.underfed as f64 > r.population as f64 / 6.0 { hungry_amid_plenty + 1 } else { 0 };
        if hungry_amid_plenty == 6 {
            flag("many go hungry for months while the granary is full", m);
        }
    }
    if extreme {
        return found;
    }
    if records.last().is_some_and(|r| r.population == 0) {
        let died = records.iter().find(|r| r.population == 0).map_or(0, |r| r.month_number);
        flag(
            match died {
                _ if start_pop < 300 => "small village died out or was abandoned",
                d if d > MANY_YEARS => "village died out after many years",
                _ => "village died out",
            },
            died,
        );
    }
    // Yearly rates, over full years only.
    let mut start = 0;
    while start + 12 <= records.len() {
        let year = &records[start..start + 12];
        start += 12;
        let pop = year.iter().map(|r| r.population as f64).sum::<f64>() / 12.0;
        if pop < 20.0 {
            continue;
        }
        let births: i64 = year.iter().map(|r| r.births).sum();
        let deaths: i64 = year.iter().map(|r| r.deaths).sum();
        // Allow for luck in small villages: four standard deviations above a
        // high but real birth rate of 6% a year.
        if births as f64 > 0.06 * pop + 4.0 * (0.06 * pop).sqrt() {
            flag("implausibly many births in a year", year[0].month_number);
        }
        if deaths as f64 / pop > 0.30 {
            flag("deaths above 30% in a year", year[0].month_number);
        }
        // Hunger is explained by an event or by too many people on the land.
        if one_village && year.iter().all(|r| r.ration < 0.8 && r.events.is_empty() && r.food_margin >= 1.05) {
            flag("a year of hunger with no event or crowding to explain it", year[0].month_number);
        }
    }
    if records.len() >= 36 && start_pop >= 50 {
        let pops: Vec<i64> = records.iter().map(|r| r.population).collect();
        let mut i = 36;
        while i < pops.len() {
            let most = pops[..=i - 36].iter().max().copied().unwrap_or(0);
            let refilling = (pops[i - 36] as f64) < REFILLING * most as f64;
            if pops[i] as f64 > 1.5 * pops[i - 36].max(1) as f64 && !refilling {
                flag("population up 50%+ in 3 years", i as i64 + 1);
                break;
            }
            i += 12;
        }
    }
    let pop = &sim.world.population;
    let (mut adults, mut women) = (0u64, 0u64);
    for i in 0..pop.len() {
        if pop.age_years(i) >= 15 {
            adults += pop.count[i] as u64;
            if pop.female[i] {
                women += pop.count[i] as u64;
            }
        }
    }
    if adults >= 40 {
        let share = women as f64 / adults as f64;
        if !(0.3..=0.7).contains(&share) {
            flag("lopsided sex ratio among adults", records.len() as i64);
        }
    }
    found
}

/// Whether `count` disasters in `runs` runs is implausible (under 1% likely)
/// if they happen in at most `allowed` of runs.
pub fn too_many(count: usize, runs: usize, allowed: f64) -> bool {
    if allowed <= 0.0 {
        return count > 0;
    }
    // The binomial tail, summed in logs.
    let ln_choose = |n: usize, k: usize| -> f64 {
        let ln_fact = |m: usize| (1..=m).map(|x| (x as f64).ln()).sum::<f64>();
        ln_fact(n) - ln_fact(k) - ln_fact(n - k)
    };
    let tail: f64 = (count..=runs)
        .map(|k| {
            (ln_choose(runs, k) + k as f64 * allowed.ln() + (runs - k) as f64 * (1.0 - allowed).max(1e-300).ln()).exp()
        })
        .sum();
    tail < 0.01
}

fn check(config: &Config, extreme: bool) -> Vec<(String, i64)> {
    match Simulation::new(config.clone()) {
        Ok(mut sim) => {
            // The state every month: land, debts, households and couples
            // consistent (what breaks for a while and mends would not show at
            // the end).
            let mut broken = Vec::new();
            for month in 1..=config.months {
                sim.step();
                broken.extend(
                    broken_invariants(&sim.world).into_iter().map(|b| (format!("broken invariant: {b}"), month)),
                );
            }
            broken.extend(problems(&sim, extreme));
            broken
        }
        Err(e) => vec![(format!("broken invariant: the setting doesn't start ({e})"), 0)],
    }
}

/// Run every setting over its seeds; returns how many settings failed.
pub fn run(full: bool) -> Result<usize, String> {
    let chosen = settings(full)?;
    let jobs: Vec<(usize, i64)> = chosen
        .iter()
        .enumerate()
        .flat_map(|(s, setting)| (0..setting.seeds as i64).map(move |seed| (s, seed)))
        .collect();
    let found: Vec<Vec<(String, i64)>> = jobs
        .par_iter()
        .with_max_len(1) // (a region's century takes minutes: never several in one thread's share)
        .map(|&(s, seed)| {
            let mut config = chosen[s].config.clone();
            config.seed = seed;
            check(&config, chosen[s].disasters_allowed.is_none())
        })
        .collect();
    let mut failures: Vec<&str> = Vec::new();
    let mut runs = 0;
    let mut next = found.iter();
    for setting in &chosen {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut examples: BTreeMap<String, String> = BTreeMap::new();
        for seed in 0..setting.seeds {
            runs += 1;
            let mut seen: Vec<&str> = Vec::new();
            for (name, month) in next.next().expect("a result per run") {
                if seen.contains(&name.as_str()) {
                    continue;
                }
                seen.push(name);
                *counts.entry(name.clone()).or_default() += 1;
                examples.entry(name.clone()).or_insert_with(|| format!("seed {seed}, month {month}"));
            }
        }
        let mut notes = Vec::new();
        let mut ordered: Vec<(&String, &usize)> = counts.iter().collect();
        ordered.sort_by(|a, b| b.1.cmp(a.1));
        let mut failed = false;
        for (name, &n) in ordered {
            let (bad, kind) = if DISASTERS.contains(&name.as_str()) {
                (too_many(n, setting.seeds, setting.disasters_allowed.unwrap_or(0.0)), "disaster")
            } else {
                let impossible = IMPOSSIBLE.contains(&name.as_str()) || name.starts_with("broken invariant");
                (true, if impossible { "impossible" } else { "nonsense" })
            };
            notes.push(format!(
                "{} {kind}: {name} in {n} of {} runs (e.g. {})",
                if bad { "FAIL" } else { "ok  " },
                setting.seeds,
                examples[name]
            ));
            failed |= bad;
        }
        if failed {
            failures.push(&setting.label);
        }
        println!("{:<4} {} ({} runs)", if failed { "FAIL" } else { "ok" }, setting.label, setting.seeds);
        for note in notes {
            println!("       {note}");
        }
    }
    let summary = if failures.is_empty() {
        "all settings passed".to_string()
    } else {
        format!("{} settings failed", failures.len())
    };
    println!("\n{runs} runs checked; {summary}");
    Ok(failures.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_disasters_in_many_runs_are_luck_and_many_are_not() {
        assert!(!too_many(2, 100, 0.05));
        assert!(too_many(15, 100, 0.05));
        assert!(too_many(1, 10, 0.0));
        assert!(!too_many(0, 10, 0.0));
    }

    #[test]
    fn every_setting_of_the_suite_reads() {
        let quick = settings(false).unwrap();
        let full = settings(true).unwrap();
        // (the quick check leaves out the biggest regions' centuries)
        assert!(quick.iter().zip(&full).all(|(q, f)| q.label == f.label && 0 < q.seeds && q.seeds <= f.seeds));
        let more: Vec<&str> = full[quick.len()..].iter().map(|s| s.label.as_str()).collect();
        assert_eq!(more, ["region of 100,000, century", "region of 100,000, enlightened, century"]);
    }

    /// A finished run of one village in which, month by month, so many people
    /// live and iron costs so many times what it did at first.
    fn story(people: &[(i64, f64)]) -> Vec<String> {
        story_with_pay(people, |_| 1.0)
    }

    /// The same, with pay in each month so many times what it was at first.
    fn story_with_pay(people: &[(i64, f64)], pay: impl Fn(usize) -> f64) -> Vec<String> {
        let mut config = econ_core::config::default_config();
        config.months = 1;
        let mut sim = Simulation::new(config).unwrap();
        sim.run();
        let usual = sim.records[0].clone();
        sim.records = people
            .iter()
            .enumerate()
            .map(|(i, &(people, times))| {
                let mut r = usual.clone();
                r.month_number = i as i64 + 1;
                r.wage *= pay(i);
                (r.population, r.workers, r.children, r.elderly) = (people, people, 0, 0);
                (r.births, r.deaths) = (0, 0);
                r.prices.iter_mut().filter(|(name, _)| name == "iron").for_each(|(_, p)| *p *= times);
                r
            })
            .collect();
        let mut found: Vec<String> = problems(&sim, false).into_iter().map(|(name, _)| name).collect();
        found.dedup();
        found
    }

    #[test]
    fn a_price_gone_wild_is_nonsense_unless_the_village_has_emptied() {
        let months = |people: i64| [vec![(1000, 1.0); 12], vec![(people, 0.04); 24]].concat();
        assert_eq!(story(&months(400)), ["a price off by 20x"]);
        assert!(story(&months(60)).is_empty(), "sixty people of a thousand make no market");
    }

    #[test]
    fn after_many_years_a_good_may_cost_more_as_pay_rises_but_not_less_as_it_falls() {
        let dear_from = |year: usize| [vec![(1000, 1.0); 12 * year], vec![(1000, 30.0); 12]].concat();
        assert_eq!(story(&dear_from(40)), ["a price off by 20x"]);
        assert!(story_with_pay(&dear_from(40), |i| if i < 240 { 1.0 } else { 4.0 }).is_empty(), "pay is fourfold");
        assert_eq!(story_with_pay(&dear_from(8), |i| if i < 12 { 1.0 } else { 4.0 }), ["a price off by 20x"]);
        let cheap = [vec![(1000, 1.0); 480], vec![(1000, 0.04); 12]].concat();
        let falls = |i| if i < 400 { 1.0 } else { 0.04 };
        assert_eq!(story_with_pay(&cheap, falls), ["a price off by 20x"], "the village has run out of coins");
    }

    #[test]
    fn a_village_may_fill_up_again_but_not_surge() {
        let years = |people: &[i64]| people.iter().flat_map(|&p| vec![(p, 1.0); 12]).collect::<Vec<_>>();
        assert_eq!(story(&years(&[1000, 1000, 1200, 1400, 1700])), ["population up 50%+ in 3 years"]);
        assert_eq!(story(&years(&[1000, 700, 700, 800, 1100])), ["population up 50%+ in 3 years"]);
        assert!(story(&years(&[1000, 300, 150, 160, 200, 250, 400])).is_empty(), "its houses stood empty");
    }

    #[test]
    fn a_big_village_may_die_out_over_many_years_but_not_within_a_few() {
        let dies_after = |years: usize| [vec![(1000, 1.0); 12 * years], vec![(0, 1.0); 12]].concat();
        assert_eq!(story(&dies_after(5)), ["village died out"]);
        let later = story(&dies_after(40));
        assert_eq!(later, ["village died out after many years"]);
        assert!(DISASTERS.contains(&later[0].as_str()), "allowed now and then");
    }
}
