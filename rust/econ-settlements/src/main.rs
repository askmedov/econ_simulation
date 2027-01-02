//! Command line: run a country of settlements, or time it.

use clap::{Args, Parser, Subcommand};
use econ_agents::year::{Column, Year, BIRTHS, COLUMNS, DEATHS, MOVED, SATISFACTION, YEAR};
use econ_agents::Script;
use econ_settlements::chronicle::Who;
use econ_settlements::order::Tally;
use econ_settlements::services::Held;
use econ_settlements::{Building, Council, Industry, Kind, Rule, Settings, Settlement, Source, Terrain, World};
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
        /// Hold the levy at this many hundredths of all pay everywhere, instead
        /// of what upkeep and works take
        #[arg(long, value_name = "PERCENT")]
        levy: Option<f32>,
        /// How much the country wants of what an industry makes, against the
        /// usual, such as "coal 3"; may be given several times
        #[arg(long, value_name = "INDUSTRY TIMES", value_parser = wanted)]
        wanted: Vec<(Industry, f32)>,
        /// Hold places to a government: democracy, aristocracy, merchants,
        /// scholars or dictatorship; or "none", for no councils but a fixed rule.
        /// For one place only, write "dictatorship in place 12"; may be given
        /// several times
        #[arg(long, value_name = "NAME", value_parser = government)]
        government: Vec<HeldTo<Option<Rule>>>,
        /// Hold what places offer to "public" (the purse has all mills, healer's
        /// houses and schools, pays what healers and teachers ask, and fills a
        /// granary) or "private" (it does none of this); for one place only,
        /// write "public in place 12"; may be given several times
        #[arg(long, value_name = "WHOSE", value_parser = services)]
        services: Vec<HeldTo<Held>>,
        /// Let one source of a say count more or less than it does by itself,
        /// such as "family 3" (of heads, wealth, learning, family and force);
        /// may be given several times
        #[arg(long, value_name = "SOURCE TIMES", value_parser = lean)]
        lean: Vec<(Source, f32)>,
        /// Nobody turns to crime
        #[arg(long)]
        no_crime: bool,
        /// Hold so many guards among 1,000 grown people in every village, town
        /// and city, instead of as many as each council would have
        #[arg(long, value_name = "NUMBER")]
        guards: Option<f32>,
        /// Hold punishment this hard everywhere, instead of as hard as each
        /// place would have it: from 0 (robbers who are caught pay) to 100 (they
        /// are hanged)
        #[arg(long, value_name = "PERCENT")]
        punishment: Option<f32>,
        /// Tell what happened in a place, by its number; 0 for the largest
        #[arg(long, value_name = "PLACE")]
        chronicle: Vec<usize>,
        /// Draw maps in the end: of the settlements, and of the land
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

/// Reads "coal 3".
fn wanted(text: &str) -> Result<(Industry, f32), String> {
    named(text, "coal 3", &Industry::ALL.map(|i| (i.name(), i)))
}

/// Reads "family 3".
fn lean(text: &str) -> Result<(Source, f32), String> {
    named(text, "family 3", &Source::ALL.map(|s| (s.name(), s)))
}

/// Reads one of these names, and how many times.
fn named<T: Copy>(text: &str, like: &str, names: &[(&str, T)]) -> Result<(T, f32), String> {
    let wrong = || format!("{text} is not written like \"{like}\"");
    let (name, times) = text.trim().split_once([' ', '=']).ok_or_else(wrong)?;
    let times = times.trim().parse().ok().filter(|times: &f32| times.is_finite() && *times >= 0.0);
    Ok((find(name, names)?, times.ok_or_else(wrong)?))
}

fn find<T: Copy>(name: &str, names: &[(&str, T)]) -> Result<T, String> {
    let found = names.iter().find(|(known, _)| *known == name).map(|x| x.1);
    found.ok_or_else(|| {
        let known: Vec<&str> = names.iter().map(|x| x.0).collect();
        format!("nothing is called {name} here; there are {}", known.join(", "))
    })
}

/// What is held to something: everybody, or the place with this number (the
/// first is 1).
#[derive(Clone, Copy)]
struct HeldTo<T> {
    what: T,
    place: Option<usize>,
}

/// Reads "democracy" or "democracy in place 12", with one of these names.
fn held_to<T: Copy>(text: &str, names: &[(&str, T)]) -> Result<HeldTo<T>, String> {
    let (name, place) = match text.trim().split_once(" in place ") {
        Some((name, place)) => (name, Some(place)),
        None => (text.trim(), None),
    };
    let place = place.map(|place| match place.trim().parse() {
        Ok(number @ 1..) => Ok(number),
        _ => Err(format!("{place} is not the number of a place")),
    });
    Ok(HeldTo { what: find(name, names)?, place: place.transpose()? })
}

/// (No rule: no councils.)
fn government(text: &str) -> Result<HeldTo<Option<Rule>>, String> {
    let held = Rule::ALL.into_iter().filter(|rule| rule.held().is_some());
    let mut names: Vec<(&str, Option<Rule>)> = held.map(|rule| (rule.name(), Some(rule))).collect();
    if !text.contains(" in place ") {
        names.push(("none", None));
    }
    held_to(text, &names)
}

fn services(text: &str) -> Result<HeldTo<Held>, String> {
    held_to(text, &[("public", Held::Public), ("private", Held::Private)])
}

fn main() -> ExitCode {
    let done = match Cli::parse().command {
        Command::Run {
            how,
            people,
            years,
            every,
            seed,
            event,
            levy,
            wanted,
            government,
            services,
            lean,
            no_crime,
            guards,
            punishment,
            chronicle,
            map,
        } => Script::read(&event.join("\n")).and_then(|script| {
            let levy_held = levy.map(|percent| (percent / 100.0).clamp(0.0, 0.9));
            let mut settings = Settings { levy_held, ..Settings::default() };
            settings.policing.crime = !no_crime;
            settings.policing.guards = guards.map(|thousandths| (thousandths / 1000.0).clamp(0.0, 0.2));
            settings.policing.hard = punishment.map(|percent| (percent / 100.0).clamp(0.0, 1.0));
            let everywhere: Vec<_> = government.iter().filter(|held| held.place.is_none()).collect();
            if everywhere.len() + !lean.is_empty() as usize > 1 {
                return Err("everybody can be held to one government only, and leaned only if held to none".into());
            }
            lean.iter().for_each(|&(source, times)| settings.governing.weights[source as usize] = times);
            for held in everywhere {
                match held.what.and_then(Rule::held) {
                    Some(weights) => settings.governing.weights = weights,
                    None => settings.governing.councils = false,
                }
            }
            settings.services.held = services.iter().find(|held| held.place.is_none()).map(|held| held.what);
            let mut world = World::found(people, settings, seed, how.cores());
            wanted.iter().for_each(|&(industry, times)| world.settlements.wanted[industry as usize] = times);
            let places = world.settlements.list.len();
            let none = |number: usize| format!("there is no place {number}: there are {places}");
            for held in &government {
                if let (Some(number), Some(rule)) = (held.place, held.what) {
                    let place = world.settlements.list.get_mut(number - 1).ok_or_else(|| none(number))?;
                    place.council.weights = rule.held();
                }
            }
            for held in &services {
                if let Some(number) = held.place {
                    let place = world.settlements.list.get_mut(number - 1).ok_or_else(|| none(number))?;
                    place.services.held = Some(held.what);
                }
            }
            if let Some(&number) = chronicle.iter().find(|&&number| number > places) {
                return Err(none(number));
            }
            script.check(&world.country)?;
            world.script = script;
            run(&mut world, years, every.max(1), map);
            chronicle.iter().for_each(|&number| tell(&world, number));
            Ok(())
        }),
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

fn run(world: &mut World, years: usize, every: usize, map: bool) {
    let start = Instant::now();
    let kinds = || Kind::ALL.iter().map(|k| k.name().split(' ').next().unwrap());
    let heads: Vec<String> = kinds().map(|k| format!("{k:>8}")).collect();
    let theirs = OF_PEOPLE.map(|c| format!("{:>7}", COLUMNS[c].name));
    println!(
        "{:>5} {:>9} | {} | {:>7} {:>7} {:>7} | {:>6} {:>6} {:>7} | {:>5} {:>5} | {:>5} {:>5} {:>5} | {}",
        "year",
        "people",
        heads.join(" "),
        "towns%",
        "markets",
        "largest",
        "homes",
        "empty%",
        "crafts%",
        "levy%",
        "purse",
        "many%",
        "few%",
        "one%",
        theirs.join(" ")
    );
    report(world, 0, None);
    let mut before = tallies(world);
    for year in 1..=years {
        if year + LATELY == years + 1 {
            before = tallies(world);
        }
        let quarters: Vec<_> = (0..YEAR).map(|_| world.live_a_quarter()).collect();
        if year % every == 0 || year == years {
            report(world, year, Some(Year::of(&quarters, &world.country)));
        }
    }
    println!();
    by_size(world);
    by_rule(world);
    services_by_rule(world);
    crime(world, &before, years.min(LATELY));
    by_country(world);
    by_industry(world);
    largest(world, 8);
    if map {
        draw(world);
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
    // (of villages, towns and cities with a council)
    let governed: u32 = census.ruled.iter().sum();
    let ruled = |rules: &[Rule]| {
        rules.iter().map(|&rule| census.ruled[rule as usize]).sum::<u32>() as f32 * 100.0 / governed.max(1) as f32
    };
    println!(
        "{year:>5} {:>9} | {} | {:>7.1} {markets:>7} {:>7} | {:>6} {:>6.1} {:>7.1} | {:>5.2} {:>5.0} | {:>5.1} {:>5.1} {:>5.1} | {}",
        census.all_people(),
        counts.join(" "),
        census.in_towns() * 100.0,
        census.largest.1,
        census.homes,
        (census.homes - census.lived_in) as f64 * 100.0 / census.homes.max(1) as f64,
        workers(2) * 100.0 / all.max(1.0),
        census.levied * 100.0,
        census.purses as f64 / census.all_people().max(1) as f64,
        ruled(&[Rule::Democracy]),
        ruled(&[Rule::Aristocracy, Rule::Merchants, Rule::Scholars]),
        ruled(&[Rule::Lordship, Rule::Dictatorship]),
        theirs.join(" ")
    );
}

/// What stands in settlements of each kind, and how people live there.
fn by_size(world: &World) {
    println!("An average settlement of each kind:");
    let buildings: Vec<String> = Building::ALL.iter().map(|b| format!("{:>14}", b.name())).collect();
    println!(
        "{:>15} {:>8} {:>7} {:>6} {:>6} {:>6} {:>6} {:>6} {}",
        "",
        "how many",
        "people",
        "homes",
        "pay",
        "ill",
        "levy%",
        "purse",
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
        let average = |what: &dyn Fn(&Settlement) -> f32| of().map(|((x, _), _)| what(x)).sum::<f32>() / n;
        let paid = of().map(|((_, c), p)| (0..5).map(|t| c.pay[t] * p.workers[t] as f32).sum::<f32>()).sum::<f32>();
        let grown = of().map(|(_, p)| p.workers.iter().sum::<u32>() as f32).sum::<f32>().max(1.0);
        let stands: Vec<String> =
            (0..Building::ALL.len()).map(|b| format!("{:>14.1}", average(&|x| x.stands[b]))).collect();
        println!(
            "{:>15} {n:>8} {:>7.0} {:>6.0} {:>6.0} {:>6.2} {:>6.2} {:>6.0} {}",
            kind.name(),
            average(&|x| x.people as f32),
            average(&|x| x.homes as f32),
            paid / grown,
            of().map(|((_, c), _)| c.illness).sum::<f32>() / n,
            average(&|x| x.purse.levy * 100.0),
            average(&|x| x.purse.coins as f32) / average(&|x| x.people as f32),
            stands.join(" ")
        );
    }
}

/// Who has the say, and what comes of it.
fn by_rule(world: &World) {
    println!("\nBy who has the say, an average village, town or city:");
    println!(
        "{:>15} {:>8} {:>7} {:>6} {:>12} {:>7} {:>10} {:>8} {:>6}",
        "", "how many", "people", "levy%", "themselves%", "guards", "grievance", "risings", "years"
    );
    let now = world.country.quarter;
    for rule in Rule::ALL {
        let of = || {
            let both = world.settlements.list.iter().zip(&world.country.places);
            both.filter(|(x, _)| x.kind >= Kind::Village && x.council.sits() && x.council.rule == rule)
        };
        let n = of().count() as f32;
        if n == 0.0 {
            continue;
        }
        let average = |what: &dyn Fn(&Settlement) -> f32| of().map(|(x, _)| what(x)).sum::<f32>() / n;
        println!(
            "{:>15} {n:>8} {:>7.0} {:>6.2} {:>12.2} {:>7.1} {:>10.3} {:>8.1} {:>6.0}",
            rule.name(),
            average(&|x| x.people as f32),
            average(&|x| x.purse.levy * 100.0),
            average(&|x| x.council.court * 100.0),
            average(&|x| x.council.guards as f32),
            of().map(|(_, p)| p.usual.grievance).sum::<f32>() / n,
            average(&|x| x.council.risings as f32),
            average(&|x| (now - x.council.since) as f32 / 4.0),
        );
    }
}

/// What is public and what private, and who decided so.
fn services_by_rule(world: &World) {
    println!("\nWhat they offer, and who has it and pays (hundredths that are private, or paid by the purse):");
    println!(
        "{:>15} {:>8} | {:>6} {:>8} {:>7} {:>7} | {:>8} {:>7} | {:>9} {:>6} {:>7} | {:>10} {:>11}",
        "",
        "how many",
        "mills%",
        "healer's",
        "schools",
        "capped%",
        "healing%",
        "school%",
        "granary%",
        "store",
        "hungry%",
        "of the levy",
        "owners have"
    );
    let s = &world.settlements.settings;
    type Ruled = fn(&Council) -> bool;
    let whose: [(&str, Ruled); 3] = [
        ("many", |c| c.rule == Rule::Democracy),
        ("few", |c| matches!(c.rule, Rule::Aristocracy | Rule::Merchants | Rule::Scholars)),
        ("one", |c| matches!(c.rule, Rule::Lordship | Rule::Dictatorship)),
    ];
    for (name, rules) in whose {
        let both = || world.settlements.list.iter().zip(&world.country.places);
        let of = || both().filter(|(x, _)| x.kind >= Kind::Village && x.council.sits() && rules(&x.council));
        let n = of().count() as f32;
        if n == 0.0 {
            continue;
        }
        let sum = |what: &dyn Fn(&Settlement) -> f32| of().map(|(x, _)| what(x)).sum::<f32>();
        let private = |what: Building| {
            let b = what as usize;
            sum(&|x| x.services.private[b]) * 100.0 / sum(&|x| x.stands[b]).max(1e-3)
        };
        let hundredths = |what: &dyn Fn(&Settlement) -> f32| sum(what) * 100.0 / n;
        let is = |so: bool| so as u32 as f32;
        // (of all that people have in coins and buildings)
        let parts = |x: &Settlement| {
            x.services.owned.iter().map(|part| part.part * s.plan(part.what).cost * x.purse.wage).sum::<f32>()
        };
        let coins = of().map(|(_, place)| place.coins() as f32).sum::<f32>();
        println!(
            "{name:>15} {n:>8} | {:>6.0} {:>8.0} {:>7.0} {:>7.0} | {:>8.0} {:>7.0} | {:>9.0} {:>6.2} {:>7.2} | {:>10.0}% {:>10.1}%",
            private(Building::Mill),
            private(Building::HealersHouse),
            private(Building::School),
            hundredths(&|x| is(x.services.cap.is_finite())),
            hundredths(&|x| x.services.paid[0]),
            hundredths(&|x| x.services.paid[1]),
            hundredths(&|x| is(x.services.store >= 1.0)),
            sum(&|x| x.services.store) / sum(&|x| x.services.used.food).max(1.0),
            hundredths(&|x| x.services.for_hungry) ,
            sum(&|x| x.purse.services) * 100.0 / sum(&|x| x.purse.levy * x.purse.paid).max(1.0),
            (sum(&parts) * 100.0 / (coins + sum(&parts)).max(1.0)).abs(),
        );
    }
}

/// Years that crime is reported over.
const LATELY: usize = 10;

fn tallies(world: &World) -> Vec<Tally> {
    world.settlements.list.iter().map(|x| x.order.tally).collect()
}

/// Who keeps order how, and what crime there was in the last `years`.
fn crime(world: &World, before: &[Tally], years: usize) {
    if !world.settlements.settings.policing.crime || years == 0 {
        return;
    }
    println!("\nCrime in the last {years} years, in villages, towns and cities (a year, of 1,000 grown people):");
    println!(
        "{:>15} {:>8} {:>9} {:>7} {:>10} {:>8} {:>7} {:>11}",
        "", "how many", "hardness", "guards", "robberies", "caught%", "hanged", "% of pay"
    );
    let all = || {
        let places = world.settlements.list.iter().zip(&world.country.places).zip(before);
        places.filter(|((x, _), _)| x.kind >= Kind::Village && x.council.sits())
    };
    let ruled = |of: &dyn Fn(&Settlement) -> bool, name: &str| {
        let sum = |what: &dyn Fn(&Settlement, &Tally) -> f32| -> f32 {
            all().filter(|((x, _), _)| of(x)).map(|((x, _), before)| what(x, before)).sum()
        };
        let n = sum(&|_, _| 1.0);
        if n == 0.0 {
            return;
        }
        let grown = all().filter(|((x, _), _)| of(x)).map(|((_, p), _)| p.workers.iter().sum::<u32>()).sum::<u32>();
        let thousand = grown.max(1) as f32 / 1000.0;
        let lately = |what: fn(&Tally) -> i64| sum(&|x, before| (what(&x.order.tally) - what(before)) as f32);
        let robberies = lately(|t| t.robberies as i64);
        let a_year = 1.0 / (thousand * years as f32);
        println!(
            "{name:>15} {n:>8} {:>9.2} {:>7.1} {:>10.2} {:>8.0} {:>7.2} {:>11.3}",
            sum(&|x, _| x.order.hard) / n,
            sum(&|x, _| x.council.guards as f32) / thousand,
            robberies * a_year,
            lately(|t| t.caught as i64) * 100.0 / robberies.max(1.0),
            lately(|t| t.hanged as i64) * a_year,
            lately(|t| t.taken) * 100.0 / (4.0 * years as f32 * sum(&|x, _| x.purse.paid)).max(1.0),
        );
    };
    ruled(&|x| x.council.ruled, "ruled by one");
    ruled(&|x| !x.council.ruled && x.council.guards > 0, "guarded");
    ruled(&|x| x.council.guards == 0, "no guards");
}

/// What happened in the place with this number, or in the largest.
fn tell(world: &World, number: usize) {
    let number = if number == 0 { world.settlements.census().largest.0 } else { number - 1 };
    let (x, place) = (&world.settlements.list[number], &world.country.places[number]);
    println!("\nPlace {}, a {} of {} people in the {}:", number + 1, x.kind.name(), x.people, x.site.terrain.name());
    x.chronicle.iter().for_each(|event| println!("  {event}"));
    let sits = |p: &&econ_agents::Person| x.council.seats.iter().any(|seat| seat.id == p.id);
    let sit: Vec<String> =
        place.people.iter().filter(sits).map(|p| Who::of(p, world.country.quarter).to_string()).collect();
    if !sit.is_empty() {
        println!("  Now on its council: {}", sit.join(", "));
    }
}

/// How people live in each kind of country.
fn by_country(world: &World) {
    println!("\nBy the country around, an average settlement that is no town:");
    println!(
        "{:>15} {:>8} {:>7} {:>7} {:>7} {:>8} {:>7} {:>11}",
        "", "how many", "people", "fields", "sheep", "fishing", "woods", "industries"
    );
    for terrain in Terrain::ALL {
        let of = || {
            let list = world.settlements.list.iter();
            list.filter(move |x| x.site.terrain == terrain && x.kind < Kind::Town && x.people > 0)
        };
        let n = of().count().max(1) as f32;
        let average = |what: &dyn Fn(&Settlement) -> f32| of().map(what).sum::<f32>() / n;
        println!(
            "{:>15} {:>8} {:>7.0} {:>7.0} {:>7.0} {:>8.0} {:>7.0} {:>11.1}",
            terrain.name(),
            of().count(),
            average(&|x| x.people as f32),
            average(&|x| x.fields),
            average(&|x| x.sheep),
            average(&|x| x.fishing),
            average(&|x| x.woods),
            average(&|x| x.jobs.iter().sum()),
        );
    }
}

/// Who makes what for the whole country.
fn by_industry(world: &World) {
    println!("\nWhat is made for the whole country:");
    println!(
        "{:>15} {:>8} {:>8} {:>10} {:>14} {:>22}",
        "", "places", "workers", "known for", "people in them", "most work, and people"
    );
    let s = &world.settlements.settings;
    let both = || world.settlements.list.iter().zip(&world.country.places);
    for industry in Industry::ALL {
        let at = industry as usize;
        let work = |(x, p): (&econ_settlements::Settlement, &econ_agents::Place)| x.work_in(p.workers[2], s)[at];
        let known = || both().filter(|(x, _)| x.known_for == Some(industry));
        let most = both().max_by(|&a, &b| work(a).total_cmp(&work(b))).expect("there are places");
        println!(
            "{:>15} {:>8} {:>8.0} {:>10} {:>14.0} {:>14.0} {:>7}",
            industry.name(),
            both().filter(|(x, _)| x.jobs[at] > 0.0).count(),
            both().map(work).sum::<f32>(),
            known().count(),
            known().map(|(x, _)| x.people as f32).sum::<f32>() / known().count().max(1) as f32,
            work(most),
            most.0.people,
        );
    }
}

/// The largest settlements, and what they live off.
fn largest(world: &World, n: usize) {
    println!("\nThe largest:");
    println!(
        "{:>6} {:>11} {:>7} {:>9} {:>7} {:>6} {:>10} {:>9} {:>11} {:>8} {:>13} {:>11}",
        "number",
        "kind",
        "in",
        "known for",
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
        let grown = place.workers.iter().sum::<u32>() as f32;
        let livings = x.livings(grown, &world.settlements.settings);
        println!(
            "{:>6} {:>11} {:>7} {:>9} {:>7} {:>6} {:>10} {:>9} {:>11.0} {:>8.0} {:>13.0} {:>11.0}",
            number + 1,
            x.kind.name(),
            x.site.terrain.name(),
            x.known_for.map_or("", Industry::name),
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
    println!("\n(. plain, = valley, ^ hills, f forest, ~ coast; i iron, l lead, c coal, s salt, p clay)");
    for row in list.chunks(world.settlements.map.across()) {
        let marks = row.iter().flat_map(|x| {
            // (two may lie in the same place: the richer is shown)
            let best = x.site.deposits.iter().max_by(|a, b| a.rich.total_cmp(&b.rich));
            [x.site.terrain.mark(), best.map_or(' ', |d| d.industry.mark())]
        });
        println!("  {}", marks.collect::<String>());
    }
}

fn time(people: usize, quarters: usize, cores: usize) {
    let settings = Settings::default();
    let World { mut country, mut settlements, usual, .. } = World::found(people, settings, 1, cores);
    let (mut theirs, mut ours) = (0.0, 0.0);
    for quarter in 0..quarters + 2 {
        let start = Instant::now();
        let mut conditions = settlements.conditions(&country, &usual);
        settlements.serve(&mut conditions);
        let handing_in = start.elapsed();
        country.live_a_quarter(&conditions);
        let lived = start.elapsed();
        settlements.go_on(&mut country, &conditions);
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
