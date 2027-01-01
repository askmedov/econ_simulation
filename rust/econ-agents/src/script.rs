//! Changes to what is handed in, by a script: what if food is three times as
//! dear in year 5?
//!
//! A script has a change on each line: when, where (everywhere unless told),
//! and what is multiplied by how much. (Danger, a levy and relief, of which
//! there usually is none, are given as they are: the share of people a quarter
//! kills, the share of pay that is taken, and the share of people there is food
//! for.)
//!
//! ```text
//! # a bad harvest, then a sickness that begins in the towns
//! year 5: food x3, firewood x1.5
//! year 7 quarters 2-3, in towns: illness x5, danger 15%
//! year 7 quarter 4 to year 8 quarter 2: illness x5
//! from year 9: pay x1.5, pay in crafts x0.8
//! ```
//!
//! It changes `Conditions` and nothing else, so it works with whatever hands
//! them in.

use crate::conditions::Conditions;
use crate::country::Country;
use crate::moving::Map;
use crate::person::{TRADES, TRADE_NAMES};
use crate::stand_in::StandIn;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Script {
    pub changes: Vec<Change>,
}

/// One thing changed, for a time, in some places. Several at once work
/// together: what is x2 and x3 is x6.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The first quarter it holds in, and the first in which it no longer does
    /// (if it ever ends). The run begins with quarter 0.
    pub from: i32,
    pub until: Option<i32>,
    pub places: Which,
    pub what: What,
    /// What it is multiplied by; of danger, the levy and relief, the share itself.
    pub by: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which {
    All,
    Towns,
    Villages,
    /// From one number to another, both included. (The first place is 0 here
    /// and 1 in a script.)
    Numbers(usize, usize),
    /// Those nearer to a place than this, itself included; the nearest
    /// neighbours are 1 away.
    Within(f32, usize),
    /// About this share of all places, spread evenly over the country.
    Share(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Food,
    Firewood,
    Goods,
    Illness,
    Danger,
    Levy,
    Relief,
    /// How much a day's rest gives, and how fast grief passes.
    Rest,
    Comfort,
    /// In one trade, or in all of them.
    Pay(Option<usize>),
    Openings(Option<usize>),
    /// Homes to be had, and newcomers let in.
    Homes,
    Newcomers,
    /// How many healers have time for, and pupils there are seats for.
    HealerRoom,
    Seats,
    HealerFee,
    SchoolFee,
    ApprenticeFee,
}

/// How a script says each of them. (Of pay and openings, those in one trade
/// too: `pay in crafts`.)
const NAMES: [(&str, What); 15] = [
    ("food", What::Food),
    ("firewood", What::Firewood),
    ("goods", What::Goods),
    ("illness", What::Illness),
    ("rest", What::Rest),
    ("comfort", What::Comfort),
    ("pay", What::Pay(None)),
    ("openings", What::Openings(None)),
    ("homes", What::Homes),
    ("newcomers", What::Newcomers),
    ("healer room", What::HealerRoom),
    ("seats", What::Seats),
    ("healer fee", What::HealerFee),
    ("school fee", What::SchoolFee),
    ("apprentice fee", What::ApprenticeFee),
];

impl Script {
    /// Reads a script. An error names the line and what is wrong with it.
    pub fn read(text: &str) -> Result<Script, String> {
        let mut changes = Vec::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim().to_lowercase();
            if !line.is_empty() {
                changes.extend(read_line(&line).map_err(|wrong| format!("line {}, \"{line}\": {wrong}", number + 1))?);
            }
        }
        Ok(Script { changes })
    }

    /// The first quarter in which anything changes.
    pub fn begins(&self) -> Option<i32> {
        self.changes.iter().map(|c| c.from).min()
    }

    /// The first quarter from which on nothing changes any more.
    pub fn settles(&self) -> i32 {
        self.changes.iter().map(|c| c.until.unwrap_or(c.from)).max().unwrap_or(0)
    }

    /// Whether every change touches some place of this country.
    pub fn check(&self, country: &Country) -> Result<(), String> {
        let map = country.map();
        let towns: Vec<bool> = country.places.iter().map(|p| p.town).collect();
        let touches = |c: &Change| (0..towns.len()).any(|number| c.places.has(number, towns[number], map));
        match self.changes.iter().find(|c| !touches(c)) {
            Some(change) => Err(format!(
                "a change ({:?} of {:?}) touches nobody: there are {} places, {} of them towns",
                change.what,
                change.places,
                towns.len(),
                towns.iter().filter(|&&town| town).count()
            )),
            None => Ok(()),
        }
    }

    /// What `around` hands in for each place this quarter, changed as the
    /// script has it.
    pub fn for_all(&self, around: &StandIn, country: &Country) -> Vec<Conditions> {
        let mut conditions = around.for_all(country);
        self.change(country, &mut conditions);
        conditions
    }

    /// Changes what is handed in for each place this quarter.
    pub fn change(&self, country: &Country, conditions: &mut [Conditions]) {
        let map = country.map();
        let now = |c: &&Change| c.from <= country.quarter && c.until.is_none_or(|until| country.quarter < until);
        for change in self.changes.iter().filter(now) {
            for (number, (conditions, place)) in conditions.iter_mut().zip(&country.places).enumerate() {
                if change.places.has(number, place.town, map) {
                    change.what.change(conditions, change.by, place.people.len());
                }
            }
        }
    }
}

impl Which {
    fn has(&self, number: usize, town: bool, map: &Map) -> bool {
        match *self {
            Which::All => true,
            Which::Towns => town,
            Which::Villages => !town,
            Which::Numbers(from, to) => (from..=to).contains(&number),
            Which::Within(reach, of) => map.distance(number, of) <= reach,
            // (multiples of the golden ratio's fraction spread out evenly)
            Which::Share(share) => (number as f64 * 0.618_033_988_749_895 + 0.5).fract() < share as f64,
        }
    }
}

impl What {
    fn change(self, c: &mut Conditions, by: f32, people: usize) {
        let trades = |which: Option<usize>| (0..TRADES).filter(move |&t| which.is_none_or(|only| only == t));
        let whole = |n: &mut u32| *n = (*n as f32 * by).round() as u32;
        match self {
            What::Food => whole(&mut c.food_price),
            What::Firewood => whole(&mut c.firewood_price),
            What::Goods => whole(&mut c.goods_price),
            What::Illness => c.illness *= by,
            // (who escapes the one can still meet the other)
            What::Danger => c.danger += by * (1.0 - c.danger),
            What::Levy => c.levy = by,
            What::Relief => c.relief = (by * people as f32).ceil() as u32,
            What::Rest => c.rest_gives *= by,
            What::Comfort => c.comfort *= by,
            What::Pay(which) => trades(which).for_each(|t| c.pay[t] *= by),
            What::Openings(which) => trades(which).for_each(|t| whole(&mut c.openings[t])),
            What::Homes => whole(&mut c.homes),
            What::Newcomers => whole(&mut c.newcomers),
            What::HealerRoom => whole(&mut c.healer_room),
            What::Seats => whole(&mut c.school_room),
            What::HealerFee => whole(&mut c.healer_fee),
            What::SchoolFee => whole(&mut c.school_fee),
            What::ApprenticeFee => whole(&mut c.apprentice_fee),
        }
    }
}

/// `when[, where]: what x2[, what x3 ...]`
fn read_line(line: &str) -> Result<Vec<Change>, String> {
    let (first, whats) = line.split_once(':').ok_or("a change looks like \"year 5: food x3\"")?;
    let (when, places) = match first.split_once(',') {
        Some((when, places)) => (when, read_places(places)?),
        None => (first, Which::All),
    };
    let (from, until) = read_when(when)?;
    whats
        .split(',')
        .map(|what| {
            let (what, by) = read_what(what.trim())?;
            Ok(Change { from, until, places, what, by })
        })
        .collect()
}

fn read_what(text: &str) -> Result<(What, f32), String> {
    for (name, what) in [("danger", What::Danger), ("levy", What::Levy), ("relief", What::Relief)] {
        if let Some(share) = text.strip_prefix(name).filter(|rest| rest.starts_with(' ')) {
            let share = read_share(share).ok_or(format!("\"{text}\" is not like \"{name} 15%\""))?;
            return Ok((what, share));
        }
    }
    let (name, times) = text.rsplit_once(" x").ok_or(format!("\"{text}\" doesn't say how much, as in \"food x3\""))?;
    // (a hundredfold is far beyond anything that has happened to prices)
    let times = times.trim().parse().ok().filter(|times| (0.0..=100.0).contains(times));
    let times = times.ok_or(format!("\"{text}\" needs a number from 0 to 100 after the x"))?;
    let name = name.trim();
    if let Some((_, what)) = NAMES.iter().find(|(known, _)| *known == name) {
        return Ok((*what, times));
    }
    let known = || {
        let names: Vec<_> = NAMES.iter().map(|(name, _)| *name).collect();
        let trades = TRADE_NAMES.join(", ");
        format!(
            "\"{name}\" is none of danger, levy, relief, {}, nor pay or openings in one trade ({trades})",
            names.join(", ")
        )
    };
    let (what, trade) = name.split_once(" in ").ok_or_else(known)?;
    let trade = TRADE_NAMES.iter().position(|t| *t == trade.trim()).ok_or_else(known)?;
    match what.trim() {
        "pay" => Ok((What::Pay(Some(trade)), times)),
        "openings" => Ok((What::Openings(Some(trade)), times)),
        _ => Err(known()),
    }
}

fn read_places(text: &str) -> Result<Which, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let wrong = || {
        format!(
            "\"{}\" is none of: in towns, in villages, in place 3, in places 3-20, within 5 of place 40, in 30% of places",
            text.trim()
        )
    };
    let number = |text: &str| text.parse().ok().filter(|&n: &usize| n > 0).map(|n| n - 1).ok_or_else(wrong);
    match words[..] {
        ["in", "towns"] => Ok(Which::Towns),
        ["in", "villages"] => Ok(Which::Villages),
        ["in", "place" | "places", numbers] => {
            let (from, to) = numbers.split_once('-').unwrap_or((numbers, numbers));
            Ok(Which::Numbers(number(from)?, number(to)?))
        }
        ["within", reach, "of", "place", of] => {
            let reach = reach.parse().ok().filter(|reach| (0.0..1e6).contains(reach)).ok_or_else(wrong)?;
            Ok(Which::Within(reach, number(of)?))
        }
        ["in", share, "of", "places"] => Ok(Which::Share(read_share(share).ok_or_else(wrong)?)),
        _ => Err(wrong()),
    }
}

/// `30%`, as 0.3.
fn read_share(text: &str) -> Option<f32> {
    let share: f32 = text.trim().strip_suffix('%')?.parse().ok()?;
    (0.0..=100.0).contains(&share).then_some(share / 100.0)
}

/// The first quarter, and the first one after.
fn read_when(text: &str) -> Result<(i32, Option<i32>), String> {
    let (from, until) = if let Some(text) = text.trim().strip_prefix("from ") {
        (read_span(text)?.0, None)
    } else if let Some((from, to)) = text.split_once(" to ") {
        (read_span(from)?.0, Some(read_span(to)?.1))
    } else {
        let (from, until) = read_span(text)?;
        (from, Some(until))
    };
    match until {
        Some(until) if until <= from => Err(format!("\"{}\" ends before it begins", text.trim())),
        _ => Ok((from, until)),
    }
}

/// `year 5`, `years 5-7`, `year 5 quarter 2` or `year 5 quarters 2-3`: the
/// first quarter, and the first one after.
fn read_span(text: &str) -> Result<(i32, i32), String> {
    let text = text.trim();
    let wrong = || {
        format!("\"{text}\" is no time such as: year 5, years 5-7, from year 5, year 5 quarter 2, year 5 quarters 2-3, year 5 to year 6 quarter 1")
    };
    let numbers = |text: &str, most: i32| {
        let (from, to) = text.split_once('-').unwrap_or((text, text));
        let number = |text: &str| text.parse().ok().filter(|n| (1..=most).contains(n)).ok_or_else(wrong);
        Ok::<(i32, i32), String>((number(from)?, number(to)?))
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    match words[..] {
        ["year" | "years", years] => {
            let (from, to) = numbers(years, 8000)?;
            Ok((from * 4 - 4, to * 4))
        }
        ["year", year, "quarter" | "quarters", quarters] => {
            let (year, (from, to)) = (numbers(year, 8000)?, numbers(quarters, 4)?);
            let start = year.0 * 4 - 4;
            if year.0 == year.1 {
                Ok((start + from - 1, start + to))
            } else {
                Err(wrong())
            }
        }
        _ => Err(wrong()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(text: &str) -> Change {
        let changes = Script::read(text).unwrap().changes;
        assert_eq!(changes.len(), 1, "{text}");
        changes[0].clone()
    }

    #[test]
    fn a_script_says_when_where_and_what_changes() {
        let when = |text: &str| {
            let change = only(&format!("{text}: food x3"));
            (change.from, change.until)
        };
        assert_eq!(when("year 1"), (0, Some(4)));
        assert_eq!(when("years 5-7"), (16, Some(28)));
        assert_eq!(when("from year 5"), (16, None));
        assert_eq!(when("From year 5 quarter 3"), (18, None));
        assert_eq!(when("year 5 quarter 2"), (17, Some(18)));
        assert_eq!(when("year 5 quarters 2-3"), (17, Some(19)));
        assert_eq!(when("year 5 quarter 4 to year 6 quarter 1"), (19, Some(21)));

        let places = |text: &str| only(&format!("year 1, {text}: food x3")).places;
        assert_eq!(places("in towns"), Which::Towns);
        assert_eq!(places("in villages"), Which::Villages);
        assert_eq!(places("in place 3"), Which::Numbers(2, 2));
        assert_eq!(places("in places 3-20"), Which::Numbers(2, 19));
        assert_eq!(places("within 5 of place 40"), Which::Within(5.0, 39));
        assert_eq!(places("in 30% of places"), Which::Share(0.3));

        for (name, what) in NAMES {
            assert_eq!(only(&format!("year 1: {name} x0.5")).what, what);
        }
        let danger = only("year 1: danger 15%");
        assert_eq!((danger.what, danger.by), (What::Danger, 0.15));
        let levy = only("year 1: levy 10%");
        assert_eq!((levy.what, levy.by), (What::Levy, 0.1));
        assert_eq!(only("year 1: relief 20%").what, What::Relief);
        assert_eq!(only("year 1: pay in crafts x0.5").what, What::Pay(Some(2)));
        assert_eq!(only("year 1: openings in healing x0").what, What::Openings(Some(3)));

        let script =
            Script::read("# nothing\n\nyear 5, in towns: food x3, pay x0.5 # two\nfrom year 9: food x2").unwrap();
        assert_eq!(script.changes.len(), 3);
        assert_eq!((script.begins(), script.settles()), (Some(16), 32));
    }

    #[test]
    fn a_script_that_makes_no_sense_is_refused_with_the_line() {
        for wrong in [
            "food x3",
            "year 5 food x3",
            "year 0: food x3",
            "year 5 quarter 5: food x3",
            "years 5-6 quarter 1: food x3",
            "years 7-5: food x3",
            "year 7 to year 5: food x3",
            "year 5: food",
            "year 5: food 3",
            "year 5: food x-1",
            "year 5: food xNaN",
            "year 5: bread x3",
            "year 5: pay in crafts",
            "year 5: pay in magic x3",
            "year 5: food in crafts x3",
            "year 5, in heaven: food x3",
            "year 5, in place 0: food x3",
            "year 5, in 130% of places: food x3",
            "year 5: food x3,",
            "year 5: danger x2",
            "year 5: danger 130%",
            "year 5: levy x2",
        ] {
            let error = Script::read(&format!("year 1: food x2\n{wrong}")).unwrap_err();
            assert!(error.starts_with("line 2"), "{wrong}: {error}");
        }
    }

    #[test]
    fn a_share_of_places_is_about_that_share_and_spread_out() {
        let map = Map::even(1000);
        let has = |share: f32, from: usize, to: usize| {
            (from..to).filter(|&number| Which::Share(share).has(number, false, &map)).count()
        };
        assert_eq!((has(0.0, 0, 1000), has(1.0, 0, 1000)), (0, 1000));
        for part in 0..10 {
            assert!((28..=32).contains(&has(0.3, part * 100, part * 100 + 100)));
        }
    }
}
