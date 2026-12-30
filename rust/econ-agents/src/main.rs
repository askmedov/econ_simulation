//! Command line: run a country of people, or time it.

use clap::{Args, Parser, Subcommand};
use econ_agents::founding::Founding;
use econ_agents::person::{TRADES, TRADE_NAMES};
use econ_agents::{Conditions, Country, Settings, StandIn, Totals};
use std::time::Instant;

#[derive(Parser)]
#[command(about = "People who each live for themselves, quarter by quarter (see econ_agent_design.md)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a country under conditions that hardly change, and report each year
    Run {
        #[command(flatten)]
        how: How,
        /// People at the start
        #[arg(long, default_value = "100k", value_parser = count)]
        people: usize,
        #[arg(long, default_value_t = 10)]
        years: i32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Make food three times as dear in this year, to see what it does
        #[arg(long, value_name = "YEAR")]
        dear_food: Option<i32>,
        /// Halve pay in crafts from this year on
        #[arg(long, value_name = "YEAR")]
        poor_crafts: Option<i32>,
    },
    /// Time a quarter at several sizes
    Time {
        #[command(flatten)]
        how: How,
        #[arg(long, value_delimiter = ',', default_value = "500k,10m,30m", value_parser = count)]
        people: Vec<usize>,
        /// Quarters timed, after two that aren't
        #[arg(long, default_value_t = 6)]
        quarters: usize,
    },
}

/// Ways to run that change the speed and no result.
#[derive(Args)]
struct How {
    /// Cores to use (all of them unless told)
    #[arg(long)]
    cores: Option<usize>,
    /// Take people one at a time, not eight
    #[arg(long)]
    one_at_a_time: bool,
}

/// Reads 500, 500k or 10m.
fn count(text: &str) -> Result<usize, String> {
    let lower = text.to_lowercase();
    let (digits, times) = match lower.strip_suffix(['k', 'm']) {
        Some(digits) => (digits, if lower.ends_with('k') { 1e3 } else { 1e6 }),
        None => (lower.as_str(), 1.0),
    };
    let n: f64 = digits.parse().map_err(|_| format!("{text} is not a number such as 500, 500k or 10m"))?;
    if n > 0.0 {
        Ok((n * times).round() as usize)
    } else {
        Err("there must be people".into())
    }
}

fn found(people: usize, seed: u64, how: &How) -> Country {
    let cores = how.cores.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    let (founding, conditions) = (Founding::default(), Conditions::default());
    let mut country = Country::found(people, &founding, Settings::default(), &conditions, seed, cores);
    country.eight &= !how.one_at_a_time;
    country
}

fn main() {
    match Cli::parse().command {
        Command::Run { how, people, years, seed, dear_food, poor_crafts } => {
            run(found(people, seed, &how), years, dear_food, poor_crafts)
        }
        Command::Time { how, people, quarters } => time(&people, quarters.max(1), &how),
    }
}

fn run(mut country: Country, years: i32, dear_food: Option<i32>, poor_crafts: Option<i32>) {
    println!("{} people in {} places", country.people(), country.places.len());
    println!(
        "{:>4} {:>11} | {:>15} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} | {:>6} | {:>8} {:>6} {:>8} {:>6} {:>8} {:>5} | {:>7} {:>8}",
        "",
        "",
        "births, deaths",
        "wed",
        "ill",
        "healer",
        "new",
        "at",
        "moved",
        "hungry",
        "satis-",
        "food and",
        "",
        "",
        "",
        "",
        "",
        "coins",
        "quarters",
    );
    println!(
        "{:>4} {:>11} | {:>15} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} | {:>6} | {:>8} {:>6} {:>8} {:>6} {:>8} {:>5} | {:>7} {:>8}",
        "year",
        "people",
        "per 1,000 a yr",
        "",
        "%",
        "%",
        "trade%",
        "school",
        "%",
        "%",
        "faction",
        "warmth",
        "health",
        "security",
        "family",
        "standing",
        "rest",
        "a head",
        "kept",
    );
    let start = Instant::now();
    for year in 1..=years {
        let mut around = StandIn::default();
        if dear_food == Some(year) {
            around.usual.food_price *= 3;
        }
        if poor_crafts.is_some_and(|from| year >= from) {
            around.usual.pay[2] /= 2.0;
        }
        let quarters: Vec<Totals> = (0..4)
            .map(|_| {
                let conditions = around.for_all(&country);
                country.live_a_quarter(&conditions)
            })
            .collect();
        report(year, &quarters, &country);
    }
    let mut workers = [0u64; TRADES];
    for place in &country.places {
        workers.iter_mut().zip(place.workers).for_each(|(all, here)| *all += here as u64);
    }
    let all = workers.iter().sum::<u64>().max(1) as f64;
    let shares = TRADE_NAMES.iter().zip(workers).map(|(name, n)| format!("{name} {:.1}%", n as f64 * 100.0 / all));
    println!("In the end: {}", shares.collect::<Vec<_>>().join(", "));
    let grown = || country.places.iter().flat_map(|p| &p.people).filter(|p| p.years(country.quarter) >= 14);
    let reads = grown().filter(|p| p.reads).count() as f64 * 100.0 / grown().count().max(1) as f64;
    println!("{reads:.1}% of the grown people read");
    println!("{} quarters in {:.2} s", years * 4, start.elapsed().as_secs_f64());
}

/// One line for a year: what happened over it, and averages of its quarters.
fn report(year: i32, quarters: &[Totals], country: &Country) {
    let people = quarters.iter().map(|t| t.people).sum::<u64>() as f64 / quarters.len() as f64;
    let over = |of: fn(&Totals) -> u64| quarters.iter().map(of).sum::<u64>() as f64;
    let average = |of: fn(&Totals) -> f64| quarters.iter().map(of).sum::<f64>() / quarters.len() as f64;
    let last = quarters.last().expect("a year has quarters");
    let share = 100.0 / quarters.len() as f64 / people;
    // What homes mean to keep, in quarters' living.
    let homes = || country.places.iter().flat_map(|p| &p.homes).filter(|h| h.grown > 0);
    let kept = homes().map(|h| h.keeps as f64).sum::<f64>() / homes().count().max(1) as f64;
    println!(
        "{year:>4} {:>11} | {:>7.1} {:>7.1} {:>5.1} {:>5.1} {:>6.1} {:>6.2} {:>6.1} {:>6.2} {:>6.1} | {:>6.3} | {:>8.2} {:>6.2} {:>8.2} {:>6.2} {:>8.2} {:>5.2} | {:>7.0} {:>8.1}",
        last.people,
        over(|t| t.births) * 1000.0 / people,
        over(|t| t.deaths) * 1000.0 / people,
        over(|t| t.weddings) * 1000.0 / people,
        over(|t| t.ill) * share,
        over(|t| t.saw_healer) * share,
        over(|t| t.changed_trade) * 100.0 / quarters.len() as f64 / average(|t| t.grown as f64),
        over(|t| t.pupils) * share,
        over(|t| t.moved) * share,
        over(|t| t.hungry) * share,
        average(Totals::average_satisfaction),
        average(Totals::average_provided),
        average(Totals::average_health),
        average(Totals::average_security),
        average(Totals::average_family),
        average(Totals::average_standing),
        average(Totals::average_rest),
        last.coins_held as f64 / last.people.max(1) as f64,
        kept,
    );
}

fn time(sizes: &[usize], quarters: usize, how: &How) {
    println!(
        "{:>11} {:>6} {:>12} {:>24} {:>16} {:>12}",
        "people", "cores", "a quarter", "a person's, on one core", "founding them", "most memory"
    );
    for &people in sizes {
        let start = Instant::now();
        let mut country = found(people, 1, how);
        let founding = start.elapsed().as_secs_f64();
        let around = StandIn::default();
        let mut quarter = || {
            let conditions = around.for_all(&country);
            country.live_a_quarter(&conditions).people
        };
        quarter();
        quarter();
        let start = Instant::now();
        let lived: u64 = (0..quarters).map(|_| quarter()).sum();
        let took = start.elapsed().as_secs_f64();
        println!(
            "{people:>11} {:>6} {:>10.4} s {:>21.1} ns {founding:>14.2} s {:>12}",
            country.cores,
            took / quarters as f64,
            took * 1e9 * country.cores as f64 / lived as f64,
            most_memory(),
        );
    }
}

/// The most memory this program has held, where the system tells.
fn most_memory() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"));
    let kb = line.and_then(|l| l.trim().trim_end_matches(" kB").parse::<u64>().ok());
    kb.map_or("?".into(), |kb| format!("{} MB", kb / 1024))
}
