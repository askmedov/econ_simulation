//! Command line: run a country of people, or time it.

use clap::{Args, Parser, Subcommand};
use econ_agents::compare::{compare, live_a_year, Gap};
use econ_agents::founding::Founding;
use econ_agents::person::{TRADES, TRADE_NAMES};
use econ_agents::year::{COLUMNS, YEAR};
use econ_agents::{Conditions, Country, Script, Settings, StandIn};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(about = "People who each live for themselves, quarter by quarter (see econ_agent_design.md)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a country and report each year
    Run {
        #[command(flatten)]
        how: How,
        #[command(flatten)]
        changes: Changes,
        /// People at the start
        #[arg(long, default_value = "100k", value_parser = count)]
        people: usize,
        #[arg(long, default_value_t = 10)]
        years: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Run the same country with and without some changes, and report the
    /// difference they make
    Compare {
        #[command(flatten)]
        how: How,
        #[command(flatten)]
        changes: Changes,
        /// People at the start
        #[arg(long, default_value = "100k", value_parser = count)]
        people: usize,
        /// Years to run (unless told, until ten years after the last change)
        #[arg(long)]
        years: Option<usize>,
        /// Do it so many times, each time with luck of its own
        #[arg(long, default_value_t = 4)]
        times: u64,
        /// The luck of the first of them
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Follow the people who live as the changes begin for so many years
        #[arg(long, value_name = "YEARS", default_value_t = 5)]
        follow: usize,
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
        /// Have so many people live in every place, to see how large ones fare
        #[arg(long, value_name = "PEOPLE", value_parser = count)]
        a_place: Option<usize>,
    },
}

/// Changes to what is handed in. Without any, conditions hardly change.
#[derive(Args)]
struct Changes {
    /// A file with a change on each line, such as "year 5: food x3" (see
    /// `scripts/` for examples)
    #[arg(long, value_name = "FILE")]
    script: Option<PathBuf>,
    /// A change such as "years 5-6, in towns: illness x20, pay x1.5"; may be
    /// given several times
    #[arg(long, value_name = "CHANGE")]
    event: Vec<String>,
}

impl Changes {
    fn read(&self) -> Result<Script, String> {
        let mut script = Script::default();
        if let Some(path) = &self.script {
            let text = std::fs::read_to_string(path).map_err(|wrong| format!("{}: {wrong}", path.display()))?;
            script = Script::read(&text).map_err(|wrong| format!("{}, {wrong}", path.display()))?;
        }
        for event in &self.event {
            script.changes.extend(Script::read(event)?.changes);
        }
        Ok(script)
    }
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
    found_as(people, &Founding::default(), seed, how)
}

fn found_as(people: usize, founding: &Founding, seed: u64, how: &How) -> Country {
    let cores = how.cores.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    let mut country = Country::found(people, founding, Settings::default(), &Conditions::default(), seed, cores);
    country.eight &= !how.one_at_a_time;
    country
}

fn main() -> ExitCode {
    let done = match Cli::parse().command {
        Command::Run { how, changes, people, years, seed } => {
            changes.read().and_then(|script| run(found(people, seed, &how), years, &script))
        }
        Command::Compare { how, changes, people, years, times, seed, follow } => changes.read().and_then(|script| {
            let years = years.unwrap_or(script.settles() as usize / YEAR + 10);
            compare_runs(|n| found(people, seed + n, &how), times.max(1), &script, years, follow)
        }),
        Command::Time { how, people, quarters, a_place } => {
            time(&people, quarters.max(1), a_place, &how);
            Ok(())
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(wrong) => {
            eprintln!("{wrong}");
            ExitCode::FAILURE
        }
    }
}

/// One line of the table: what stands first in it, and a cell for each column,
/// so much wider than usual.
fn line(first: &str, wider: usize, cell: impl Fn(usize) -> String) -> String {
    let mut line = format!("{first:>8}");
    for (c, column) in COLUMNS.iter().enumerate() {
        line += if column.line { " | " } else { " " };
        line += &format!("{:>1$}", cell(c), column.wide + wider);
    }
    line
}

fn run(mut country: Country, years: usize, script: &Script) -> Result<(), String> {
    script.check(&country)?;
    let around = StandIn::default();
    println!("{} people in {} places", country.people(), country.places.len());
    println!("{}", line("year", 0, |c| COLUMNS[c].name.into()));
    let start = Instant::now();
    for year in 1..=years {
        let lived = live_a_year(&mut country, &around, script, |_| ());
        println!("{}", line(&year.to_string(), 0, |c| format!("{:.1$}", lived.0[c], COLUMNS[c].decimals)));
    }
    let mut workers = [0u64; TRADES];
    for place in &country.places {
        workers.iter_mut().zip(place.workers).for_each(|(all, here)| *all += here as u64);
    }
    let all = workers.iter().sum::<u64>().max(1) as f64;
    let trades = TRADE_NAMES.iter().zip(workers).filter(|(_, n)| *n > 0);
    let shares = trades.map(|(name, n)| format!("{name} {:.1}%", n as f64 * 100.0 / all));
    println!("In the end: {}", shares.collect::<Vec<_>>().join(", "));
    let grown = || country.places.iter().flat_map(|p| &p.people).filter(|p| p.years(country.quarter) >= 14);
    let reads = grown().filter(|p| p.reads).count() as f64 * 100.0 / grown().count().max(1) as f64;
    println!("{reads:.1}% of the grown people read");
    println!("{} quarters in {:.2} s", years * YEAR, start.elapsed().as_secs_f64());
    Ok(())
}

fn compare_runs(
    found: impl Fn(u64) -> Country,
    times: u64,
    script: &Script,
    years: usize,
    follow: usize,
) -> Result<(), String> {
    let begins = script.begins().ok_or("there is nothing to compare: give a --script or an --event")? as usize;
    let country = found(0);
    script.check(&country)?;
    if begins >= years * YEAR {
        return Err(format!("nothing changes before year {}: run it for longer", begins / YEAR + 1));
    }
    println!(
        "{} people in {} places, {times} times with and without the changes",
        country.people(),
        country.places.len()
    );
    let start = Instant::now();
    let countries = std::iter::once(country).chain((1..times).map(&found));
    let compared = compare(countries, &StandIn::default(), script, years, follow);

    println!("\nThe difference each year (people and coins a head in %; brackets: may be chance; dot: next to none)");
    println!("{}", line("year", 2, |c| COLUMNS[c].name.into()));
    let (from, decimals) = (compared.from, |c: usize| COLUMNS[c].decimals.max(COLUMNS[c].in_per_cent as usize));
    println!("{}", line("without", 2, |c| format!("{:.1$}", compared.without(c, from, years), COLUMNS[c].decimals)));
    let row = |first: &str, from: usize, to: usize| {
        let cell = |c: usize| {
            let Gap { gap, clear } = compared.gap(c, from, to);
            let text = format!("{gap:+.0$}", decimals(c));
            if !text.contains(|c| ('1'..='9').contains(&c)) {
                ".".into()
            } else if clear {
                text
            } else {
                format!("({text})")
            }
        };
        println!("{}", line(first, 2, cell));
    };
    for year in from..years {
        row(&(year + 1).to_string(), year, year + 1);
    }
    row("all", from, years);

    let followed = follow.min(years - from);
    if followed == 0 {
        return Ok(());
    }
    println!("\nThe same people {followed} years on, without the changes and with them");
    println!(
        "{:>14} {:>9} | {:>13} | {:>13} | {:>13} | {:>15} | {:>13}",
        "", "people", "died %", "moved %", "new trade %", "satisfaction*", "coins a head*"
    );
    for group in compared.fared.iter().filter(|group| group.people > 0) {
        let two = |[a, b]: [f64; 2], decimals: usize| format!("{a:.decimals$} {b:>6.decimals$}");
        println!(
            "{:>14} {:>9} | {:>13} | {:>13} | {:>13} | {:>15} | {:>13}",
            group.name,
            group.people / times,
            two(group.share(group.died), 1),
            two(group.share(group.moved), 1),
            two(group.share(group.changed_trade), 1),
            if group.in_both > 0 { two(group.satisfaction(), 3) } else { "".into() },
            if group.in_both > 0 { two(group.coins(), 0) } else { "".into() },
        );
    }
    println!("* of those who were grown and lived through it in both; satisfaction over the whole time");
    println!("{times} times {years} years in {:.2} s", start.elapsed().as_secs_f64());
    Ok(())
}

fn time(sizes: &[usize], quarters: usize, a_place: Option<usize>, how: &How) {
    let mut founding = Founding::default();
    if let Some(n) = a_place {
        founding = Founding { village: (n, n + 1), town: n, ..founding };
    }
    println!(
        "{:>11} {:>6} {:>12} {:>24} {:>16} {:>12}",
        "people", "cores", "a quarter", "a person's, on one core", "founding them", "most memory"
    );
    for &people in sizes {
        let start = Instant::now();
        let mut country = found_as(people, &founding, 1, how);
        let took_founding = start.elapsed().as_secs_f64();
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
            "{people:>11} {:>6} {:>10.4} s {:>21.1} ns {took_founding:>14.2} s {:>12}",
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
