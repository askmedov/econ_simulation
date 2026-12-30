//! Command line: run a country of people, or time it.

use clap::{Args, Parser, Subcommand};
use econ_agents::founding::Founding;
use econ_agents::{Conditions, Country, Settings, Totals};
use std::time::Instant;

#[derive(Parser)]
#[command(about = "People who each live for themselves, quarter by quarter (see econ_agent_design.md)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a country under conditions that don't change, and report each year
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
        Command::Run { how, people, years, seed, dear_food } => run(found(people, seed, &how), years, dear_food),
        Command::Time { how, people, quarters } => time(&people, quarters.max(1), &how),
    }
}

fn run(mut country: Country, years: i32, dear_food: Option<i32>) {
    println!("{} people in {} places", country.people(), country.places.len());
    println!(
        "{:>4} {:>11} | {:>7} {:>7} {:>5} {:>6} | {:>6} | {:>8} {:>6} {:>8} {:>6} {:>8} | {:>7}",
        "", "", "births", "deaths", "ill", "hungry", "satis-", "food and", "", "", "", "", "coins",
    );
    println!(
        "{:>4} {:>11} | {:>15} {:>5} {:>6} | {:>6} | {:>8} {:>6} {:>8} {:>6} {:>8} | {:>7}",
        "year",
        "people",
        "per 1,000 a yr",
        "%",
        "%",
        "faction",
        "warmth",
        "health",
        "security",
        "family",
        "standing",
        "a head",
    );
    let start = Instant::now();
    for year in 1..=years {
        let mut conditions = Conditions::default();
        if dear_food == Some(year) {
            conditions.food_price *= 3;
        }
        let conditions = vec![conditions; country.places.len()];
        let quarters: Vec<Totals> = (0..4).map(|_| country.live_a_quarter(&conditions)).collect();
        report(year, &quarters);
    }
    println!("{} quarters in {:.2} s", years * 4, start.elapsed().as_secs_f64());
}

/// One line for a year: what happened over it, and averages of its quarters.
fn report(year: i32, quarters: &[Totals]) {
    let people = quarters.iter().map(|t| t.people).sum::<u64>() as f64 / quarters.len() as f64;
    let over = |of: fn(&Totals) -> u64| quarters.iter().map(of).sum::<u64>() as f64;
    let average = |of: fn(&Totals) -> f64| quarters.iter().map(of).sum::<f64>() / quarters.len() as f64;
    let last = quarters.last().expect("a year has quarters");
    let share = 100.0 / quarters.len() as f64 / people;
    println!(
        "{year:>4} {:>11} | {:>7.1} {:>7.1} {:>5.1} {:>6.1} | {:>7.3} | {:>8.2} {:>6.2} {:>8.2} {:>6.2} {:>8.2} | {:>7.0}",
        last.people,
        over(|t| t.births) * 1000.0 / people,
        over(|t| t.deaths) * 1000.0 / people,
        over(|t| t.ill) * share,
        over(|t| t.hungry) * share,
        average(Totals::average_satisfaction),
        average(Totals::average_provided),
        average(Totals::average_health),
        average(Totals::average_security),
        average(Totals::average_family),
        average(Totals::average_standing),
        last.coins_held as f64 / last.people.max(1) as f64,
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
        let conditions = vec![Conditions::default(); country.places.len()];
        for _ in 0..2 {
            country.live_a_quarter(&conditions);
        }
        let start = Instant::now();
        let lived: u64 = (0..quarters).map(|_| country.live_a_quarter(&conditions).people).sum();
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
