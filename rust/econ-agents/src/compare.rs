//! The same country with and without a script's changes.
//!
//! Both runs have the same people and the same luck, so they are one run up
//! to the year in which the script begins, and what sets them apart from
//! then on comes from the change. Not all of it is what the change does: once
//! somebody lives elsewhere or a child is born in one run only, later chances
//! fall differently too. Several runs with luck of their own tell the two
//! apart.

use crate::country::Country;
use crate::person::{FINE, TRADES, TRADE_NAMES};
use crate::script::Script;
use crate::stand_in::StandIn;
use crate::year::{Year, COLUMNS, YEAR};

/// Without the change, and with it.
pub type Pair<T> = [T; 2];

pub struct Comparison {
    /// For each run, each year without the change and with it.
    pub runs: Vec<Vec<Pair<Year>>>,
    /// The first year (counted from 0) in which they can differ.
    pub from: usize,
    /// How the same people fared in both, group by group, over all runs.
    pub fared: Vec<Fared>,
}

/// Compares runs of so many years, one for each country, and follows the people who live as the script begins for `follow` years.
pub fn compare(
    countries: impl Iterator<Item = Country>,
    around: &StandIn,
    script: &Script,
    years: usize,
    follow: usize,
) -> Comparison {
    let from = (script.begins().unwrap_or(0) as usize / YEAR).min(years);
    let mut fared: Vec<Fared> = GROUPS.iter().map(|&name| Fared { name, ..Fared::default() }).collect();
    let runs = countries.map(|mut without| {
        let nothing = Script::default();
        let mut rows = Vec::with_capacity(years);
        for _ in 0..from {
            rows.push([live_a_year(&mut without, around, &nothing, |_| ()); 2]);
        }
        let followed = Followed::of(&without);
        let mut countries = [without.clone(), without];
        let mut lives = [followed.nobody_yet(), followed.nobody_yet()];
        for year in from..years {
            let scripts = [&nothing, script];
            let mut row = [Year::default(); 2];
            for k in 0..2 {
                let look = |country: &Country| {
                    if year < from + follow {
                        followed.look(country, &mut lives[k]);
                    }
                };
                row[k] = live_a_year(&mut countries[k], around, scripts[k], look);
            }
            rows.push(row);
        }
        followed.sum_up(&lives, &mut fared);
        rows
    });
    Comparison { runs: runs.collect(), from, fared }
}

/// Lives a year and tells what it was like; `after` gets a look at the country
/// after each quarter.
pub fn live_a_year(country: &mut Country, around: &StandIn, script: &Script, mut after: impl FnMut(&Country)) -> Year {
    let mut quarters = Vec::with_capacity(YEAR);
    for _ in 0..YEAR {
        let conditions = script.for_all(around, country);
        quarters.push(country.live_a_quarter(&conditions));
        after(country);
    }
    Year::of(&quarters, country)
}

/// How far the runs with the change are from those without, on average, and
/// whether that is more than chance would make of it.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub gap: f64,
    /// Unknown (true) with a single run.
    pub clear: bool,
}

impl Comparison {
    /// Over the years `from` up to `to`, by column of `year::COLUMNS`: people
    /// and coins in per cent, everything else as the difference.
    pub fn gap(&self, column: usize, from: usize, to: usize) -> Gap {
        let gaps: Vec<f64> = self
            .runs
            .iter()
            .map(|years| {
                let [without, with] = [0, 1].map(|k| average(years[from..to].iter().map(|pair| pair[k].0[column])));
                if COLUMNS[column].in_per_cent {
                    (with / without.max(1e-9) - 1.0) * 100.0
                } else {
                    with - without
                }
            })
            .collect();
        let gap = average(gaps.iter().copied());
        let n = gaps.len() as f64;
        let spread = gaps.iter().map(|x| (x - gap).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
        // (three standard errors: chance alone goes beyond that in about 6 of
        // 100 cases with four runs, and in fewer with more)
        Gap { gap, clear: gaps.len() == 1 || gap.abs() > 3.0 * (spread / n).sqrt() }
    }

    /// What it is like without the change, on average over some years.
    pub fn without(&self, column: usize, from: usize, to: usize) -> f64 {
        average(self.runs.iter().flat_map(|years| &years[from..to]).map(|pair| pair[0].0[column]))
    }
}

fn average(of: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = of.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / f64::max(n, 1.0)
}

/// Everybody is in one group of each kind: by what their home holds a head, by
/// trade (children by their mother's or father's), by where they live and by
/// age, all as the script begins.
const GROUPS: [&str; 5 + TRADES + 2 + 5] = [
    "poorest fifth",
    "second fifth",
    "third fifth",
    "fourth fifth",
    "richest fifth",
    TRADE_NAMES[0],
    TRADE_NAMES[1],
    TRADE_NAMES[2],
    TRADE_NAMES[3],
    TRADE_NAMES[4],
    TRADE_NAMES[5],
    TRADE_NAMES[6],
    TRADE_NAMES[7],
    "in villages",
    "in towns",
    "under 14",
    "14 to 24",
    "25 to 39",
    "40 to 59",
    "60 and over",
];
const KINDS: usize = 4;

/// How a group fared without the change and with it.
#[derive(Clone, Debug, Default)]
pub struct Fared {
    pub name: &'static str,
    pub people: u64,
    /// How many had died in the end; how many of the living lived elsewhere,
    /// and had another trade.
    pub died: Pair<u64>,
    pub moved: Pair<u64>,
    pub changed_trade: Pair<u64>,
    /// How many lived through it in both runs and were grown as it began, and
    /// sums over them: satisfaction (its average over the time) and farthings
    /// held a head in the end.
    pub in_both: u64,
    pub satisfied: Pair<f64>,
    pub held: Pair<f64>,
}

impl Fared {
    /// Per cent of all who were there.
    pub fn share(&self, of: Pair<u64>) -> Pair<f64> {
        of.map(|n| n as f64 * 100.0 / self.people.max(1) as f64)
    }

    pub fn satisfaction(&self) -> Pair<f64> {
        self.satisfied.map(|sum| sum / self.in_both.max(1) as f64)
    }

    pub fn coins(&self) -> Pair<f64> {
        self.held.map(|sum| sum / self.in_both.max(1) as f64)
    }
}

/// Who lives as the script begins, by their number.
struct Followed {
    who: Vec<Option<Who>>,
    /// The quarter that begins.
    since: i32,
}

#[derive(Clone, Copy)]
struct Who {
    groups: [u8; KINDS],
    place: u32,
    trade: u8,
    grown: bool,
}

/// What became of somebody in one of the runs.
#[derive(Clone, Copy, Default)]
struct Lived {
    /// The last quarter they were seen in, and the sum of their satisfaction.
    seen: i32,
    satisfied: u32,
    held: f32,
    place: u32,
    trade: u8,
}

/// Everybody, with the number of their place and what their home holds a head.
fn everybody(country: &Country) -> impl Iterator<Item = (usize, &crate::person::Person, f32)> {
    country.places.iter().enumerate().flat_map(|(number, place)| {
        place.people.iter().map(move |p| {
            let home = &place.homes[p.home as usize];
            (number, p, home.coins as f32 / home.members.max(1) as f32)
        })
    })
}

impl Followed {
    fn of(country: &Country) -> Followed {
        let mut held: Vec<f32> = everybody(country).map(|(_, _, held)| held).collect();
        held.sort_unstable_by(f32::total_cmp);
        let fifths: [f32; 4] = std::array::from_fn(|i| held[(i + 1) * held.len() / 5]);
        let most = everybody(country).map(|(_, p, _)| p.id).max().unwrap_or(0);
        let mut who = vec![None; most as usize + 1];
        for (place, p, held) in everybody(country) {
            let years = p.years(country.quarter);
            let fifth = fifths.iter().filter(|&&from| held >= from).count();
            let age = [14, 25, 40, 60].iter().filter(|&&from| years >= from).count();
            let town = country.places[place].town as usize;
            let groups = [fifth, 5 + p.trade as usize, 5 + TRADES + town, 7 + TRADES + age].map(|g| g as u8);
            let grown = years >= country.settings().grown;
            who[p.id as usize] = Some(Who { groups, place: place as u32, trade: p.trade, grown });
        }
        Followed { who, since: country.quarter }
    }

    fn nobody_yet(&self) -> Vec<Lived> {
        vec![Lived::default(); self.who.len()]
    }

    /// Notes how everybody followed is as a quarter has ended.
    fn look(&self, country: &Country, lives: &mut [Lived]) {
        for (place, p, held) in everybody(country) {
            if let Some(life) = lives.get_mut(p.id as usize) {
                let satisfied = life.satisfied + p.satisfaction as u32;
                *life = Lived { seen: country.quarter, satisfied, held, place: place as u32, trade: p.trade };
            }
        }
    }

    fn sum_up(&self, lives: &Pair<Vec<Lived>>, fared: &mut [Fared]) {
        let last = lives.iter().flatten().map(|l| l.seen).max().unwrap_or(0);
        let quarters = (last - self.since).max(1) as f64;
        for (id, who) in self.who.iter().enumerate() {
            let Some(who) = who else { continue };
            let both = [lives[0][id], lives[1][id]];
            let alive = both.map(|l| l.seen == last);
            for group in who.groups {
                let group = &mut fared[group as usize];
                group.people += 1;
                let lived_through = who.grown && alive[0] && alive[1];
                group.in_both += lived_through as u64;
                for k in 0..2 {
                    group.died[k] += !alive[k] as u64;
                    group.moved[k] += (alive[k] && both[k].place != who.place) as u64;
                    // (a child takes up a trade in any case)
                    group.changed_trade[k] += (alive[k] && who.grown && both[k].trade != who.trade) as u64;
                    if lived_through {
                        group.satisfied[k] += both[k].satisfied as f64 / quarters / FINE as f64;
                        group.held[k] += both[k].held as f64;
                    }
                }
            }
        }
    }
}
