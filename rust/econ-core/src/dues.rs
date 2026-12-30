//! Rents and tolls: what the lords who found villages and market towns lay
//! out for them, and what they take (Python's `DuesConfig`).
//!
//! Empty land and a market place cost a lord nothing but the chance of
//! them; settling people on them does. He finds the timber, the road, the
//! mill and the market place, and pays those who come for building them. He
//! does it for the rents and tolls that follow: once the first years are
//! past, a money rent for every plot of new land and every family's plot in
//! a new town, and from the first day a toll on what is carted between the
//! town and its villages. So a place is founded only where the lords around
//! can raise what it takes, and where it is worth it to them.
//!
//! The old villages' lords take their share of the harvest, as before (see
//! `lords`); and what the old towns pay theirs is in the prices and wages
//! they started with.

use crate::config::{Config, DuesConfig};
use crate::geography::Geography;
use crate::households::Households;
use crate::lords::{self, Lords};

/// What a lord lays out and takes, by place and by month.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dues {
    /// Per place: the month a lord founded it (none: before the start).
    pub founded: Vec<Option<i64>>,
    /// Per place: what the use of a plot was worth last month, in coins a year.
    pub plot_rent: Vec<f64>,
    pub flows: Flows,
}

/// A month's coins between the founding lords and their people.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flows {
    /// Laid out by the lords for new places.
    pub laid_out: f64,
    /// Rents paid them, in coins, and rations taken for want of those.
    pub rents: f64,
    pub grain: f64,
    pub tolls: f64,
}

impl Dues {
    pub fn none(n: usize) -> Dues {
        Dues { founded: vec![None; n], plot_rent: vec![0.0; n], flows: Flows::default() }
    }

    /// One place more, which nobody has founded yet.
    pub fn add_place(&mut self) {
        let Dues { founded, plot_rent, flows: _ } = self;
        founded.push(None);
        plot_rent.push(0.0);
    }

    /// The share of its land's worth each place pays its founder in rent:
    /// nothing in the first `free_years`, nor where he takes a share of the
    /// harvest instead, nor in a town, which has no land.
    pub fn rent_share(&self, month: i64, geo: &Geography, cfg: &DuesConfig) -> Vec<f64> {
        let pays = |v: usize| cfg.enabled && !geo.town[v] && self.rent_is_due(v, month, cfg);
        (0..self.founded.len()).map(|v| if pays(v) { cfg.land_rent } else { 0.0 }).collect()
    }

    fn rent_is_due(&self, place: usize, month: i64, cfg: &DuesConfig) -> bool {
        self.founded[place].is_some_and(|since| (month - since) as f64 >= 12.0 * cfg.free_years)
    }
}

/// The toll on what is carted between `market` and its villages, as a share
/// of its price: what the lord of a town founded since the start takes.
pub fn toll(config: &Config, market: usize) -> f64 {
    let town = &config.villages[market];
    if config.dues.enabled && town.kind == "town" && town.population == 0 {
        config.dues.toll
    } else {
        0.0
    }
}

/// A place a lord thinks of founding.
pub struct Venture {
    /// The families he would settle, and a month's wage there.
    pub families: f64,
    pub wage: f64,
    /// What it will bring in a year once it has grown: rents and tolls.
    pub rents: f64,
    pub tolls: f64,
}

impl Venture {
    /// What it takes to found it.
    pub fn outlay(&self, config: &Config) -> f64 {
        config.dues.outlay_months * self.wage * self.families
    }

    /// Whether it is worth that: land sells for some years of its rent, and
    /// he goes without the rents of the first.
    pub fn pays(&self, config: &Config) -> bool {
        let years = config.credit.years_purchase;
        let worth = self.rents * (years - config.dues.free_years).max(0.0) + self.tolls * years;
        worth >= self.outlay(config)
    }

    /// What the lords of the places `near` lay out for it, each from his
    /// purse; nothing if places are founded for nothing. None if it isn't
    /// worth it to them, or they haven't the coins.
    pub fn laid_out(&self, purses: &mut [f64], near: &[bool], config: &Config) -> Option<Vec<(usize, f64)>> {
        if !config.dues.enabled {
            return Some(Vec::new());
        }
        self.pays(config).then(|| raise(purses, near, self.outlay(config))).flatten()
    }
}

/// The lords of the places `near` raise `coins` from their `purses`, each in
/// step with what he holds, if they have as much between them. Returns what
/// each pays.
pub fn raise(purses: &mut [f64], near: &[bool], coins: f64) -> Option<Vec<(usize, f64)>> {
    let held: f64 = (0..near.len()).filter(|&v| near[v]).map(|v| purses[v].max(0.0)).sum();
    if held < coins || held <= 0.0 {
        return None;
    }
    let paid: Vec<(usize, f64)> =
        (0..near.len()).filter(|&v| near[v] && purses[v] > 0.0).map(|v| (v, coins * purses[v] / held)).collect();
    paid.iter().for_each(|&(v, coins)| purses[v] -= coins);
    Some(paid)
}

/// Once a year the founding lords collect their rents: `land_rent` of what
/// the use of it is worth for every plot a family holds in a village, and in
/// a town `burgage_rent` months of its wage from every family, once the
/// first years are past. Paid in coins, but not those a family must `keep`;
/// for the rest he takes grain, and what they still can't pay he lets go,
/// all of it where there is a `famine`. Households with nobody left (`living`
/// false) pay nothing. Returns rations taken per place.
#[allow(clippy::too_many_arguments)]
pub fn collect_rents(
    dues: &mut Dues,
    households: &mut Households,
    lord: &mut Lords,
    month: i64,
    geo: &Geography,
    wage: &[f64],
    food_price: &[f64],
    famine: &[bool],
    living: &[bool],
    keep: &[f64],
    config: &Config,
) -> Vec<f64> {
    let cfg = &config.dues;
    let n = wage.len();
    let asks: Vec<bool> = (0..n).map(|v| !famine[v] && dues.rent_is_due(v, month, cfg)).collect();
    let due: Vec<Option<f64>> = (0..households.len())
        .map(|h| match households.location[h] as usize {
            v if !asks[v] || !living[h] => None,
            v if geo.town[v] => Some(cfg.burgage_rent * wage[v]),
            v => Some(cfg.land_rent * dues.plot_rent[v] * households.land[h]),
        })
        .collect();
    let paid = lords::collect(households, &due, food_price, Some(keep), n);
    for v in 0..n {
        lord.purse[v] += paid.coins[v];
        lord.barn[v] += paid.grain[v];
    }
    dues.flows.rents += paid.coins.iter().sum::<f64>();
    dues.flows.grain += paid.grain.iter().sum::<f64>();
    paid.grain
}
