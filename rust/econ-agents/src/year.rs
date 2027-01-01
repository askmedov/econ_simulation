//! A year in numbers, for the reports.

use crate::country::Country;
use crate::totals::Totals;

/// Quarters in a year.
pub const YEAR: usize = 4;

/// One number told of each year.
pub struct Column {
    pub name: &'static str,
    /// How wide to print it, with how many decimals, and whether a line comes
    /// before it.
    pub wide: usize,
    pub decimals: usize,
    pub line: bool,
    /// Whether two runs are compared in per cent, or by the difference.
    pub in_per_cent: bool,
    of: fn(&Of) -> f64,
}

/// What a year's numbers are worked out from.
struct Of<'a> {
    quarters: &'a [Totals],
    country: &'a Country,
    /// People on average.
    people: f64,
}

impl Of<'_> {
    /// How many it happened to in the year, for each 1,000 people.
    fn a_thousand(&self, of: fn(&Totals) -> u64) -> f64 {
        self.sum(of) * 1000.0 / self.people
    }

    /// Per cent of all people, in a quarter.
    fn share(&self, of: fn(&Totals) -> u64) -> f64 {
        self.sum(of) * 100.0 / self.people / self.quarters.len() as f64
    }

    fn sum(&self, of: fn(&Totals) -> u64) -> f64 {
        self.quarters.iter().map(of).sum::<u64>() as f64
    }

    fn average(&self, of: fn(&Totals) -> f64) -> f64 {
        self.quarters.iter().map(of).sum::<f64>() / self.quarters.len() as f64
    }

    fn last(&self) -> &Totals {
        self.quarters.last().expect("a year has quarters")
    }
}

const fn column(name: &'static str, wide: usize, decimals: usize, of: fn(&Of) -> f64) -> Column {
    Column { name, wide, decimals, line: false, in_per_cent: false, of }
}

pub const PEOPLE: usize = 0;
pub const BIRTHS: usize = 1;
pub const DEATHS: usize = 2;
pub const WEDDINGS: usize = 3;
pub const NEW_TRADE: usize = 6;
pub const MOVED: usize = 8;
pub const HUNGRY: usize = 9;
pub const SATISFACTION: usize = 10;
pub const GRIEVANCE: usize = 11;
pub const HELD: usize = 18;

/// People are counted at the year's end. Births, deaths and weddings are per
/// 1,000 people a year. The ill, those who saw a healer, changed trade
/// (of the grown), are at school, moved or went hungry are per cent in a
/// quarter. Satisfaction, its parts and grievance go from 0 to 1.
pub const COLUMNS: [Column; 20] = [
    Column { line: true, in_per_cent: true, ..column("people", 10, 0, |y| y.last().people as f64) },
    Column { line: true, ..column("births", 6, 1, |y| y.a_thousand(|t| t.births)) },
    column("deaths", 6, 1, |y| y.a_thousand(|t| t.deaths)),
    column("wed", 5, 1, |y| y.a_thousand(|t| t.weddings)),
    column("ill%", 5, 1, |y| y.share(|t| t.ill)),
    column("healer", 6, 1, |y| y.share(|t| t.saw_healer)),
    column("trade%", 6, 2, |y| {
        y.sum(|t| t.changed_trade) * 100.0 / y.quarters.len() as f64 / y.average(|t| t.grown as f64)
    }),
    column("school", 6, 1, |y| y.share(|t| t.pupils)),
    column("moved%", 6, 2, |y| y.share(|t| t.moved)),
    column("hungry", 6, 1, |y| y.share(|t| t.hungry)),
    Column { line: true, ..column("satisf.", 7, 3, |y| y.average(Totals::average_satisfaction)) },
    column("griev.", 6, 3, |y| y.average(Totals::average_grievance)),
    Column { line: true, ..column("fed", 5, 2, |y| y.average(Totals::average_provided)) },
    column("health", 6, 2, |y| y.average(Totals::average_health)),
    column("secure", 6, 2, |y| y.average(Totals::average_security)),
    column("family", 6, 2, |y| y.average(Totals::average_family)),
    column("stands", 6, 2, |y| y.average(Totals::average_standing)),
    column("rest", 5, 2, |y| y.average(Totals::average_rest)),
    Column {
        line: true,
        in_per_cent: true,
        ..column("coins", 6, 0, |y| y.last().coins_held as f64 / y.last().people.max(1) as f64)
    },
    // (quarters' living that homes mean to keep)
    column("kept", 5, 1, |y| {
        let homes = || y.country.places.iter().flat_map(|p| &p.homes).filter(|h| h.grown > 0);
        homes().map(|h| h.keeps as f64).sum::<f64>() / homes().count().max(1) as f64
    }),
];

/// By column.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Year(pub [f64; COLUMNS.len()]);

impl Year {
    /// Of its quarters, and the country as it is after them.
    pub fn of(quarters: &[Totals], country: &Country) -> Year {
        let people = quarters.iter().map(|t| t.people).sum::<u64>() as f64 / quarters.len() as f64;
        let of = Of { quarters, country, people: people.max(1.0) };
        Year(std::array::from_fn(|c| (COLUMNS[c].of)(&of)))
    }
}
