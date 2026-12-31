//! Command line: run a country of settlements, or time it.

use clap::{Args, Parser, Subcommand};
use econ_agents::year::{Column, Year, BIRTHS, COLUMNS, DEATHS, MOVED, SATISFACTION, YEAR};
use econ_agents::Script;
use econ_settlements::{Building, Kind, Settings, World};
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(about = "Settlements that house people, build, grow and shrink (see settlement_design.md)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a country and report how its settlements fare
    Run {
        #[command(flatten)]
        how: How,
        /// People at the start
        #[arg(long, default_value = "100k", value_parser = count)]
        people: usize,
        #[arg(long, default_value_t = 100)]
        years: usize,
        /// A line for every so many years
        #[arg(long, default_value_t = 10)]
        every: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// A change to what is handed in, such as "years 5-6: danger 15%"
        /// (written as for econ-agents); may be given several times
        #[arg(long, value_name = "CHANGE")]
        event: Vec<String>,
        /// Draw a map in the end
        #[arg(long)]
        map: bool,
    },
    /// Time a quarter, and how much of it the settlements take
    Time {
        #[command(flatten)]
        how: How,
        #[arg(long, value_delimiter = ',', default_value = "500k,10m", value_parser = count)]
        people: Vec<usize>,
        /// Quarters timed, after two that aren't
        #[arg(long, default_value_t = 12)]
        quarters: usize,
    },
}

#[derive(Args)]
struct How {
    /// Cores to use (all of them unless told). Changes no result.
    #[arg(long)]
    cores: Option<usize>,
}

impl How {
    fn cores(&self) -> usize {
        self.cores.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
    }
}

/// Reads 500, 500k or 10m.
fn count(text: &str) -> Result<usize, String> {
    let lower = text.to_lowercase();
    let (digits, times) = match lower.strip_suffix(['k', 'm']) {
        Some(digits) => (digits, if lower.ends_with('k') { 1e3 } else { 1e6 }),
        None => (lower.as_str(), 1.0),
    };
    let n: f64 = digits.parse().map_err(|_| format!("{text} is not a number such as 500, 500k or 10m"))?;
    if n >= 1.0 {
        Ok((n * times).round() as usize)
    } else {
        Err("there must be people".into())
    }
}

fn main() -> ExitCode {
    let done = match Cli::parse().command {
        Command::Run { how, people, years, every, seed, event, map } => {
            Script::read(&event.join("\n")).and_then(|script| {
                let mut world = World::found(people, Settings::default(), seed, how.cores());
                script.check(&world.country)?;
                world.script = script;
                run(world, years, every.max(1), map);
                Ok(())
            })
        }
        Command::Time { how, people, quarters } => {
            people.iter().for_each(|&people| time(people, quarters.max(1), how.cores()));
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

const OF_PEOPLE: [usize; 4] = [BIRTHS, DEATHS, MOVED, SATISFACTION];

fn run(mut world: World, years: usize, every: usize, map: bool) {
    let start = Instant::now();
    let kinds = || Kind::ALL.iter().map(|k| k.name().split(' ').next().unwrap());
    let heads: Vec<String> = kinds().map(|k| format!("{k:>8}")).collect();
    let theirs = OF_PEOPLE.map(|c| format!("{:>7}", COLUMNS[c].name));
    println!(
        "{:>5} {:>9} | {} | {:>7} {:>7} {:>7} | {:>6} {:>6} {:>6} | {}",
        "year",
        "people",
        heads.join(" "),
        "towns%",
        "markets",
        "largest",
        "homes",
        "empty%",
        "crafts%",
        theirs.join(" ")
    );
    report(&world, 0, None);
    for year in 1..=years {
        let quarters: Vec<_> = (0..YEAR).map(|_| world.live_a_quarter()).collect();
        if year % every == 0 || year == years {
            report(&world, year, Some(Year::of(&quarters, &world.country)));
        }
    }
    println!();
    by_size(&world);
    largest(&world, 5);
    if map {
        draw(&world);
    }
    println!("{} quarters in {:.2} s", years * YEAR, start.elapsed().as_secs_f64());
}

fn report(world: &World, year: usize, lived: Option<Year>) {
    let census = world.settlements.census();
    let counts: Vec<String> = census.settlements.iter().map(|n| format!("{n:>8}")).collect();
    let markets = world.settlements.list.iter().filter(|x| x.has_market()).count();
    let workers = |t: usize| world.country.places.iter().map(|p| p.workers[t] as f64).sum::<f64>();
    let all: f64 = (0..5).map(workers).sum();
    let theirs = OF_PEOPLE.map(|c| {
        let Column { decimals, .. } = COLUMNS[c];
        lived.map_or(format!("{:>7}", ""), |year| format!("{:>7.decimals$}", year.0[c]))
    });
    println!(
        "{year:>5} {:>9} | {} | {:>7.1} {markets:>7} {:>7} | {:>6} {:>6.1} {:>6.1}  | {}",
        census.all_people(),
        counts.join(" "),
        census.in_towns() * 100.0,
        census.largest.1,
        census.homes,
        (census.homes - census.lived_in) as f64 * 100.0 / census.homes.max(1) as f64,
        workers(2) * 100.0 / all.max(1.0),
        theirs.join(" ")
    );
}

/// What stands in settlements of each kind, and how people live there.
fn by_size(world: &World) {
    println!("An average settlement of each kind:");
    let buildings: Vec<String> = Building::ALL.iter().map(|b| format!("{:>14}", b.name())).collect();
    println!(
        "{:>15} {:>6} {:>7} {:>6} {:>6} {:>6} {}",
        "",
        "how many",
        "people",
        "homes",
        "pay",
        "ill",
        buildings.join(" ")
    );
    let conditions = world.settlements.conditions(&world.country, &world.usual);
    for kind in Kind::ALL {
        let of = || {
            world
                .settlements
                .list
                .iter()
                .zip(&conditions)
                .zip(&world.country.places)
                .filter(|((x, _), _)| x.kind == kind)
        };
        let n = of().count() as f32;
        if n == 0.0 {
            continue;
        }
        let average =
            |what: &dyn Fn(&econ_settlements::Settlement) -> f32| of().map(|((x, _), _)| what(x)).sum::<f32>() / n;
        let paid = of().map(|((_, c), p)| (0..5).map(|t| c.pay[t] * p.workers[t] as f32).sum::<f32>()).sum::<f32>();
        let grown = of().map(|(_, p)| p.workers.iter().sum::<u32>() as f32).sum::<f32>().max(1.0);
        let stands: Vec<String> =
            (0..Building::ALL.len()).map(|b| format!("{:>14.1}", average(&|x| x.stands[b]))).collect();
        println!(
            "{:>15} {n:>8} {:>7.0} {:>6.0} {:>6.0} {:>6.2} {}",
            kind.name(),
            average(&|x| x.people as f32),
            average(&|x| x.homes as f32),
            paid / grown,
            of().map(|((_, c), _)| c.illness).sum::<f32>() / n,
            stands.join(" ")
        );
    }
}

/// The largest settlements, and what they live off.
fn largest(world: &World, n: usize) {
    println!("\nThe largest:");
    println!(
        "{:>6} {:>11} {:>7} {:>6} {:>10} {:>9} {:>11} {:>8} {:>13} {:>11}",
        "number",
        "kind",
        "people",
        "homes",
        "to be had",
        "craftsmen",
        "livings for",
        "land for",
        "market people",
        "city people"
    );
    let mut order: Vec<usize> = (0..world.settlements.list.len()).collect();
    order.sort_by_key(|&number| (std::cmp::Reverse(world.settlements.list[number].people), number));
    for &number in order.iter().take(n) {
        let (x, place) = (&world.settlements.list[number], &world.country.places[number]);
        let livings = x.livings(place.workers.iter().sum::<u32>() as f32, &world.settlements.settings);
        println!(
            "{number:>6} {:>11} {:>7} {:>6} {:>10} {:>9} {:>11.0} {:>8.0} {:>13.0} {:>11.0}",
            x.kind.name(),
            x.people,
            x.homes,
            x.homes_to_be_had(&world.settlements.settings),
            place.workers[2],
            livings[2],
            livings[0],
            x.market_people,
            x.city_people
        );
    }
}

fn draw(world: &World) {
    let list = &world.settlements.list;
    println!("\n(C city, T town, v village, o hamlet, . roadside house; * has a market)");
    for row in list.chunks(world.settlements.map.across()) {
        let marks = row.iter().flat_map(|x| [x.kind.mark(), if x.has_market() { '*' } else { ' ' }]);
        println!("  {}", marks.collect::<String>());
    }
}

fn time(people: usize, quarters: usize, cores: usize) {
    let settings = Settings::default();
    let World { mut country, mut settlements, usual, .. } = World::found(people, settings, 1, cores);
    let (mut theirs, mut ours) = (0.0, 0.0);
    for quarter in 0..quarters + 2 {
        let start = Instant::now();
        let conditions = settlements.conditions(&country, &usual);
        let handing_in = start.elapsed();
        country.live_a_quarter(&conditions);
        let lived = start.elapsed();
        settlements.go_on(&mut country);
        if quarter >= 2 {
            theirs += (lived - handing_in).as_secs_f64();
            ours += (start.elapsed() - lived + handing_in).as_secs_f64();
        }
    }
    let quarters = quarters as f64;
    println!(
        "{people:>10} people, {:>6} settlements, {cores} cores: a quarter takes the people {:.4} s and the settlements {:.5} s ({:.2}%)",
        settlements.list.len(),
        theirs / quarters,
        ours / quarters,
        ours * 100.0 / theirs
    );
}
