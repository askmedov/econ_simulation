//! Months gathered into quarters: how a run's results are kept and shown.
//!
//! The simulation goes month by month: people work, trade, eat, marry,
//! borrow and move every month, and a harvest or a famine is a matter of
//! months. Over 10, 50 or 100 years nobody reads 1,200 of them, so what a
//! run leaves is gathered here into calendar quarters. Only the results
//! are: a quarter is read from its months and changes none of them, and
//! `Every::Month` gives the months as they were.
//!
//! What happened over the quarter is added up (births, grain grown, coins
//! lent), what there is at a moment is taken at the quarter's end (people,
//! savings, debts, the woods), and prices, pay and shares are averaged
//! over its months.

use std::ops::Range;

use crate::metrics::{Cell, MonthRecord};

/// How often results are kept and shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Every {
    Month,
    #[default]
    Quarter,
}

impl Every {
    /// Steps of it in a year.
    pub fn a_year(self) -> usize {
        match self {
            Every::Month => 12,
            Every::Quarter => 4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Every::Month => "month",
            Every::Quarter => "quarter",
        }
    }
}

/// How a measure's months make a quarter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// Added up: what happened over the quarter.
    Sum,
    /// Averaged: a price, or the share of something.
    Mean,
    /// As it was at the quarter's end.
    End,
}

impl Over {
    /// `values`, one a month, as the quarter's one (0 for no months).
    pub fn of(self, values: impl Iterator<Item = f64>) -> f64 {
        let (mut sum, mut last, mut n) = (0.0, 0.0, 0usize);
        for x in values {
            sum += x;
            last = x;
            n += 1;
        }
        match self {
            Over::Sum => sum,
            Over::Mean if n > 0 => sum / n as f64,
            Over::Mean => 0.0,
            Over::End => last,
        }
    }
}

/// The quarter of the year a calendar month (1-12) is in, 1-4.
pub fn quarter_of(month: i64) -> i64 {
    (month - 1) / 3 + 1
}

/// The months of each step, as ranges of `records`: each month on its own,
/// or each calendar quarter (the first or last may have fewer than three,
/// if the run starts or ends inside one).
pub fn steps(records: &[MonthRecord], every: Every) -> Vec<Range<usize>> {
    if every == Every::Month {
        return (0..records.len()).map(|t| t..t + 1).collect();
    }
    let mut out: Vec<Range<usize>> = Vec::with_capacity(records.len() / 3 + 2);
    for (t, r) in records.iter().enumerate() {
        match out.last_mut() {
            Some(q) if records[q.start].year == r.year && quarter_of(records[q.start].month) == quarter_of(r.month) => {
                q.end = t + 1;
            }
            _ => out.push(t..t + 1),
        }
    }
    out
}

/// A quarter of a run.
#[derive(Clone, Debug, PartialEq)]
pub struct Quarter {
    /// From the start, 1 = the first.
    pub number: i64,
    pub year: i64,
    /// 1-4, 1 = January to March.
    pub quarter: i64,
    /// Months of the run in it (3, but for a quarter cut short).
    pub months: usize,
    /// The share of its need the region ate in the quarter's hungriest
    /// month (the average can hide a hungry June).
    pub worst_ration: f64,
    /// The quarter's measures, by their monthly names; its month and month
    /// number are the quarter's last.
    pub record: MonthRecord,
}

/// A run's records by calendar quarter.
pub fn quarters(records: &[MonthRecord]) -> Vec<Quarter> {
    steps(records, Every::Quarter)
        .into_iter()
        .enumerate()
        .map(|(i, months)| {
            let months = &records[months];
            Quarter {
                number: i as i64 + 1,
                year: months[0].year,
                quarter: quarter_of(months[0].month),
                months: months.len(),
                worst_ration: months.iter().map(|m| m.ration).fold(f64::INFINITY, f64::min),
                record: gathered(months),
            }
        })
        .collect()
}

/// A run's records at each step: its months as they are, or its quarters.
pub fn every(records: &[MonthRecord], every: Every) -> Vec<MonthRecord> {
    match every {
        Every::Month => records.to_vec(),
        Every::Quarter => quarters(records).into_iter().map(|q| q.record).collect(),
    }
}

impl Quarter {
    /// The quarter as one flat row of (name, value): which it is, then the
    /// measures under their monthly names.
    pub fn flat(&self) -> Vec<(String, Cell)> {
        let mut row = vec![
            ("quarter_number".to_string(), Cell::Int(self.number)),
            ("year".to_string(), Cell::Int(self.year)),
            ("quarter".to_string(), Cell::Int(self.quarter)),
            ("months".to_string(), Cell::Int(self.months as i64)),
            ("worst_ration".to_string(), Cell::Float(self.worst_ration)),
        ];
        self.record.visit(|name, cell| {
            if !matches!(name, "month_number" | "year" | "month") {
                row.push((name.to_string(), cell));
            }
        });
        row
    }
}

/// The records of some months (at least one) as one. Every field is named,
/// so that a new measure can't be left out: say here how it adds up.
fn gathered(months: &[MonthRecord]) -> MonthRecord {
    let last = &months[months.len() - 1];
    let count = |f: fn(&MonthRecord) -> i64| months.iter().map(f).sum::<i64>();
    let sum = |f: fn(&MonthRecord) -> f64| Over::Sum.of(months.iter().map(f));
    let mean = |f: fn(&MonthRecord) -> f64| Over::Mean.of(months.iter().map(f));
    // (a price is averaged by name: a trade can't come or go within a run)
    let prices = last
        .prices
        .iter()
        .enumerate()
        .map(|(p, (name, _))| (name.clone(), Over::Mean.of(months.iter().map(|m| m.prices[p].1))))
        .collect();
    // (every event of the quarter once, in the order they came)
    let mut events: Vec<&str> = Vec::new();
    for name in months.iter().flat_map(|m| m.events.split('+')).filter(|name| !name.is_empty()) {
        if !events.contains(&name) {
            events.push(name);
        }
    }
    MonthRecord {
        month_number: last.month_number,
        year: last.year,
        month: last.month,
        population: last.population,
        children: last.children,
        workers: last.workers,
        elderly: last.elderly,
        households: last.households,
        weddings: count(|m| m.weddings),
        births: count(|m| m.births),
        deaths: count(|m| m.deaths),
        food_produced: sum(|m| m.food_produced),
        food_needed: sum(|m| m.food_needed),
        food_eaten: sum(|m| m.food_eaten),
        own_food: sum(|m| m.own_food),
        foraged: sum(|m| m.foraged),
        grain_sold: sum(|m| m.grain_sold),
        ration: mean(|m| m.ration),
        food_spoiled: sum(|m| m.food_spoiled),
        food_lost: sum(|m| m.food_lost),
        food_levied: sum(|m| m.food_levied),
        food_to_seed: sum(|m| m.food_to_seed),
        meat: sum(|m| m.meat),
        seed_store: last.seed_store,
        sown: last.sown,
        animals: last.animals,
        animals_lost: sum(|m| m.animals_lost),
        animals_sold: sum(|m| m.animals_sold),
        animal_price: mean(|m| m.animal_price),
        debt: last.debt,
        debtors: last.debtors,
        interest: sum(|m| m.interest),
        borrowed: sum(|m| m.borrowed),
        repaid: sum(|m| m.repaid),
        repaid_in_grain: sum(|m| m.repaid_in_grain),
        debts_cancelled: sum(|m| m.debts_cancelled),
        debts_written_off: sum(|m| m.debts_written_off),
        land_sold: sum(|m| m.land_sold),
        land_foreclosed: sum(|m| m.land_foreclosed),
        animals_foreclosed: sum(|m| m.animals_foreclosed),
        land_price: mean(|m| m.land_price),
        food_rent: sum(|m| m.food_rent),
        lord_carted: sum(|m| m.lord_carted),
        lord_sold: sum(|m| m.lord_sold),
        lord_relief: sum(|m| m.lord_relief),
        lord_barn: last.lord_barn,
        lord_purse: last.lord_purse,
        state_tax: sum(|m| m.state_tax),
        tax_grain: sum(|m| m.tax_grain),
        laid_out: sum(|m| m.laid_out),
        new_rents: sum(|m| m.new_rents),
        new_rent_grain: sum(|m| m.new_rent_grain),
        tolls: sum(|m| m.tolls),
        state_purse: last.state_purse,
        food_requisitioned: sum(|m| m.food_requisitioned),
        town_price: mean(|m| m.town_price),
        grain_exported: sum(|m| m.grain_exported),
        grain_imported: sum(|m| m.grain_imported),
        town_purse: last.town_purse,
        town_people: last.town_people,
        town_ration: mean(|m| m.town_ration),
        market_price: mean(|m| m.market_price),
        dealers_grain: last.dealers_grain,
        dealers_cash: last.dealers_cash,
        grain_beyond: sum(|m| m.grain_beyond),
        grain_between_towns: sum(|m| m.grain_between_towns),
        wool_sold: sum(|m| m.wool_sold),
        staples_bought: mean(|m| m.staples_bought),
        crafts_sold: sum(|m| m.crafts_sold),
        crafts_bought: sum(|m| m.crafts_bought),
        staples_from_beyond: mean(|m| m.staples_from_beyond),
        coins_lost: last.coins_lost, // (since the start)
        emigrants: count(|m| m.emigrants),
        immigrants: count(|m| m.immigrants),
        families_left: count(|m| m.families_left),
        moved_within: count(|m| m.moved_within),
        appeal: mean(|m| m.appeal),
        empty_villages: last.empty_villages,
        new_villages: last.new_villages,
        new_village_people: last.new_village_people,
        new_towns: last.new_towns,
        new_town_people: last.new_town_people,
        farmland: last.farmland,
        food_emigrated: sum(|m| m.food_emigrated),
        food_stock: last.food_stock,
        food_margin: mean(|m| m.food_margin),
        food_cover: last.food_cover,
        wage_cover: mean(|m| m.wage_cover),
        food_price: mean(|m| m.food_price),
        wage: mean(|m| m.wage),
        savings: last.savings,
        money_months: last.money_months,
        business_cash: last.business_cash,
        treasury: last.treasury,
        councils: last.councils,
        officials: last.officials,
        taxes: sum(|m| m.taxes),
        food_reserve: last.food_reserve,
        relief: sum(|m| m.relief),
        cash_relief: sum(|m| m.cash_relief),
        healers: last.healers,
        treated: count(|m| m.treated),
        shared: sum(|m| m.shared),
        underfed: mean(|m| m.underfed as f64).round() as i64,
        landless: last.landless,
        landless_ration: mean(|m| m.landless_ration),
        poorest_fifth_ration: mean(|m| m.poorest_fifth_ration),
        warmth: mean(|m| m.warmth),
        clothing: sum(|m| m.clothing),
        homespun: sum(|m| m.homespun),
        harvest_help: sum(|m| m.harvest_help),
        kin_help: sum(|m| m.kin_help),
        woods: last.woods,
        woods_burned: sum(|m| m.woods_burned),
        soil: last.soil,
        job_changes: count(|m| m.job_changes),
        prices,
        jobs: last.jobs.clone(),
        avg_health: mean(|m| m.avg_health),
        poor_health: mean(|m| m.poor_health as f64).round() as i64,
        accidents: count(|m| m.accidents),
        events: events.join("+"),
        output: sum(|m| m.output),
        cost_of_living: mean(|m| m.cost_of_living),
        real_wage: mean(|m| m.real_wage),
        coins_held: last.coins_held,
        coins_gained: sum(|m| m.coins_gained),
        family_income: sum(|m| m.family_income),
        wealth_gini: last.wealth_gini,
        top_tenth_wealth: last.top_tenth_wealth,
        wealth: last.wealth,
        // (already over the last twelve months)
        life_expectancy: last.life_expectancy,
        children_a_woman: last.children_a_woman,
        couples_who_plan: last.couples_who_plan,
        under_five_deaths: last.under_five_deaths,
        life_expectancy_poor: last.life_expectancy_poor,
        life_expectancy_rich: last.life_expectancy_rich,
        disease: last.disease,
        interest_rate: mean(|m| m.interest_rate),
        lenders_coins: last.lenders_coins,
        lenders_claims: last.lenders_claims,
        lenders_lent: sum(|m| m.lenders_lent),
        lenders_repaid: sum(|m| m.lenders_repaid),
        lenders_lost: sum(|m| m.lenders_lost),
        lenders_spent: sum(|m| m.lenders_spent),
        lenders_land: last.lenders_land,
        lenders_land_taken: sum(|m| m.lenders_land_taken),
        lenders_land_sold: sum(|m| m.lenders_land_sold),
        lenders_rent: sum(|m| m.lenders_rent),
        real_output: sum(|m| m.real_output),
        technique: last.technique,
        farm_technique: last.farm_technique,
        literacy: last.literacy,
        sharpness: last.sharpness,
        openness: last.openness,
        people_around: last.people_around,
        coal_dug: sum(|m| m.coal_dug),
        heat_from_coal: mean(|m| m.heat_from_coal),
        inventions: count(|m| m.inventions),
    }
}

/// How the months of a per-place series of the simulation's
/// (`simulation::PLACE_SERIES`) make a quarter.
pub fn place_series(name: &str) -> Over {
    match name {
        "births" | "deaths" | "left" | "arrived" | "sent" | "wool" | "output" => Over::Sum,
        "population" | "wealth" | "owed_to_lenders" | "lenders_land" | "technique" | "literacy" | "homes_on_coal"
        | "disease" => Over::End,
        "ration" | "food_price" | "staples_bought" | "cost_of_living" | "underfed" | "land_price" | "interest_rate" => {
            Over::Mean
        }
        _ => unreachable!("say how {name} adds up over a quarter"),
    }
}

/// A series of (months x places) gathered to `steps` (see `steps`).
pub fn by_place(months: &[Vec<f64>], steps: &[Range<usize>], over: Over) -> Vec<Vec<f64>> {
    steps
        .iter()
        .map(|step| {
            let here = &months[step.clone()];
            (0..here[0].len()).map(|v| over.of(here.iter().map(|month| month[v]))).collect()
        })
        .collect()
}

/// Write a run's quarters as CSV, as `metrics::write_csv` writes its months.
pub fn write_csv(records: &[MonthRecord], path: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
    for (i, quarter) in quarters(records).iter().enumerate() {
        let row = quarter.flat();
        if i == 0 {
            write!(out, "{}\r\n", row.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(","))?;
        }
        write!(out, "{}\r\n", row.iter().map(|(_, cell)| cell.csv()).collect::<Vec<_>>().join(","))?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(month_number: i64, start_month: i64) -> MonthRecord {
        let calendar = start_month - 1 + month_number - 1;
        MonthRecord { month_number, year: calendar / 12 + 1, month: calendar % 12 + 1, ..Default::default() }
    }

    #[test]
    fn quarters_follow_the_calendar_and_may_be_cut_short_at_the_ends() {
        let from = |start: i64, months: i64| -> Vec<(i64, i64, usize)> {
            let records: Vec<MonthRecord> = (1..=months).map(|m| month(m, start)).collect();
            quarters(&records).iter().map(|q| (q.year, q.quarter, q.months)).collect()
        };
        assert_eq!(from(1, 6), [(1, 1, 3), (1, 2, 3)]);
        assert_eq!(from(9, 6), [(1, 3, 1), (1, 4, 3), (2, 1, 2)]);
        assert_eq!(from(1, 1200).len(), 400);
        assert_eq!(from(1, 0), []);
    }

    #[test]
    fn what_happened_is_added_up_what_there_is_is_the_last_and_prices_are_averaged() {
        let mut months: Vec<MonthRecord> = (1..=3).map(|m| month(m, 1)).collect();
        for (i, m) in months.iter_mut().enumerate() {
            let i = i as i64;
            m.births = 10 + i;
            m.population = 100 + i;
            m.food_price = 1.0 + i as f64;
            m.ration = [1.0, 0.7, 1.0][i as usize];
            m.prices = vec![("salt".into(), 2.0 * i as f64)];
            m.jobs = vec![("farming".into(), 50 - i)];
            m.events = ["drought", "drought+plague", ""][i as usize].into();
        }
        let q = &quarters(&months)[0];
        assert_eq!((q.record.births, q.record.population), (33, 102));
        assert_eq!((q.record.food_price, q.record.prices[0].1), (2.0, 2.0));
        assert_eq!(q.record.jobs[0].1, 48);
        assert_eq!(q.record.events, "drought+plague");
        assert!((q.record.ration - 0.9).abs() < 1e-12);
        assert_eq!(q.worst_ration, 0.7, "the hungriest month is kept beside the average");
        assert_eq!((q.record.month_number, q.record.month), (3, 3));
    }

    #[test]
    fn every_place_series_says_how_it_adds_up_over_a_quarter() {
        for name in crate::simulation::PLACE_SERIES {
            place_series(name);
        }
        let months: Vec<Vec<f64>> = (0..6).map(|t| vec![t as f64, 1.0]).collect();
        let steps = [0..3, 3..6];
        assert_eq!(by_place(&months, &steps, Over::Sum), [[3.0, 3.0], [12.0, 3.0]]);
        assert_eq!(by_place(&months, &steps, Over::Mean), [[1.0, 1.0], [4.0, 1.0]]);
        assert_eq!(by_place(&months, &steps, Over::End), [[2.0, 1.0], [5.0, 1.0]]);
    }

    #[test]
    fn a_month_on_its_own_gathers_to_itself() {
        let mut one = month(5, 1);
        one.population = 7;
        one.events = "frost".into();
        one.prices = vec![("salt".into(), 0.3)];
        assert_eq!(gathered(std::slice::from_ref(&one)), one);
        assert_eq!(every(std::slice::from_ref(&one), Every::Month), [one]);
    }
}
