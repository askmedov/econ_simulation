//! Longer lives: deaths that fall as people get richer (Python's
//! `LivesConfig`).
//!
//! Most of the deaths of England around 1300 were from fevers, fluxes and
//! chests, the diseases of dirt, cold and crowding, and most of the dead
//! were children. How heavy that burden of disease lies on a family
//! depends on how it lives (a sound house, clean linen, a good table), on
//! what its place has built (wells, drains, privies), and on whether people
//! know what keeps them well: the rich of 1300 did not, and died nearly as
//! young as the poor. The same burden dulls the wits of the grown (see
//! `technology`). Hunger, cold and events kill besides, as before.

use crate::config::{Config, LivesConfig};
use crate::grid::div_or;
use crate::rules::OLDEST;

/// How heavily disease lies on each place.
#[derive(Clone, Debug, PartialEq)]
pub struct Lives {
    /// How well each place lives: what its pay buys a head, in months of a
    /// grown-up's necessities, averaged over the last years (empty until
    /// the first month tells).
    pub living: Vec<f64>,
    /// What each place has built against disease: 0 as in 1300, toward 1
    /// the better it has long lived; below 0 where it lives worse.
    pub works: Vec<f64>,
    /// The burden of disease (0-1), averaged over each place's people, as
    /// `TechnologyConfig.disease_burden` gives 1300's.
    pub burden: Vec<f64>,
}

/// How far beyond (or short of) 1300's a living is that is `times` as good:
/// 0 as good, a third twice as good, toward 1 the better; -1 with nothing.
pub fn well_off(times: f64) -> f64 {
    1.0 - 2.0 / (times.max(0.0) + 1.0)
}

/// How much of what a good living can do for health people get where this
/// share of them read.
pub fn know_how(literacy: f64, cfg: &LivesConfig) -> f64 {
    cfg.unread + (1.0 - cfg.unread) * literacy.clamp(0.0, 1.0)
}

impl Lives {
    /// Lives as a run starts, if deaths follow riches: every place with
    /// `initial_works`, its families living as in 1300.
    pub fn start(literacy: &[f64], config: &Config) -> Option<Lives> {
        let cfg = &config.lives;
        cfg.enabled.then(|| {
            let mut lives =
                Lives { living: Vec::new(), works: vec![cfg.initial_works; literacy.len()], burden: Vec::new() };
            lives.burden = (0..literacy.len()).map(|v| lives.at(v, 0.0, literacy, config)).collect();
            lives
        })
    }

    /// One place more, with nobody ill in it (see `live_as`).
    pub fn add_place(&mut self) {
        let Lives { living, works, burden } = self;
        // (nobody's living is known before the first month)
        [works, burden].into_iter().for_each(|x| x.push(0.0));
        if !living.is_empty() {
            living.push(0.0);
        }
    }

    /// Place `v` lives as the people of place `from` do.
    pub fn live_as(&mut self, from: usize, v: usize) {
        let Lives { living, works, burden } = self;
        for x in [living, works, burden].into_iter().filter(|x| !x.is_empty()) {
            x[v] = x[from];
        }
    }

    /// The burden on a family this well off (see `well_off`) in place `v`.
    fn at(&self, v: usize, well_off: f64, literacy: &[f64], config: &Config) -> f64 {
        let cfg = &config.lives;
        let living = cfg.own_part * well_off + (1.0 - cfg.own_part) * self.works[v];
        let spared = cfg.most * know_how(literacy[v], cfg) * living;
        (config.technology.disease_burden * (1.0 - spared)).clamp(0.0, 1.0)
    }

    /// A month: each place's living moves toward what its pay `buys` a head
    /// now, and it builds toward what its living bears.
    pub fn month(&mut self, buys: &[f64], config: &Config) {
        let cfg = &config.lives;
        if self.living.is_empty() {
            self.living = buys.to_vec();
        }
        for v in 0..buys.len() {
            self.living[v] += (buys[v] - self.living[v]) / cfg.living_months.max(1.0);
            let bears = well_off(self.living[v] / cfg.living_in_1300);
            self.works[v] += (bears - self.works[v]) / cfg.works_months.max(1.0);
        }
    }

    /// The burden on each family, against 1300's (1: as heavy), given its
    /// size, home and `living` (see `family_living`). Each place's `burden`
    /// is its people's average.
    pub fn on_families(
        &mut self,
        size: &[f64],
        home: &[u32],
        living: &[f64],
        literacy: &[f64],
        config: &Config,
    ) -> Vec<f64> {
        let cfg = &config.lives;
        let n = self.works.len();
        let (mut people, mut ill) = (vec![0.0; n], vec![0.0; n]);
        let burden: Vec<f64> = (0..size.len())
            .map(|h| {
                let v = home[h] as usize;
                let b = self.at(v, well_off(living[h] / cfg.living_in_1300), literacy, config);
                people[v] += size[h];
                ill[v] += size[h] * b;
                b / cfg.burden_in_1300
            })
            .collect();
        self.burden = (0..n).map(|v| div_or(ill[v], people[v], self.burden[v])).collect();
        burden
    }
}

/// What each place's pay buys a head this month, in months of a grown-up's
/// `necessities`, given what each family's workers earn (`pay`).
pub fn pay_buys(size: &[f64], home: &[u32], pay: &[f64], necessities: &[f64]) -> Vec<f64> {
    let (people, earned) = (by_place(size, home, necessities.len()), by_place(pay, home, necessities.len()));
    (0..necessities.len()).map(|v| div_or(earned[v], people[v] * necessities[v], 0.0)).collect()
}

/// Each family's living, as its place's (`places`) is shared: as farm
/// income is, `labor_share` of it by what its workers earn a head (few
/// hands and many small children live poorly) and the rest by what it owns
/// a head.
pub fn family_living(
    size: &[f64],
    home: &[u32],
    pay: &[f64],
    wealth: &[f64],
    places: &[f64],
    config: &Config,
) -> Vec<f64> {
    let n = places.len();
    let owns: Vec<f64> = wealth.iter().map(|w| w.max(0.0)).collect();
    let (people, earned, owned) = (by_place(size, home, n), by_place(pay, home, n), by_place(&owns, home, n));
    let by_work = config.food.labor_share;
    (0..size.len())
        .map(|h| {
            let v = home[h] as usize;
            // (a head, against its place's mean)
            let share = |of: f64, total: f64| div_or(of * people[v], size[h] * total, 0.0);
            places[v] * (by_work * share(pay[h], earned[v]) + (1.0 - by_work) * share(owns[h], owned[v]))
        })
        .collect()
}

fn by_place(of: &[f64], home: &[u32], n: usize) -> Vec<f64> {
    let mut sum = vec![0.0; n];
    for (x, &v) in of.iter().zip(home) {
        sum[v as usize] += x;
    }
    sum
}

/// Of each age's usual deaths (in years, to `OLDEST`), the share that
/// disease takes in 1300: most of children's, few of the old's.
pub fn disease_share(config: &Config) -> Vec<f64> {
    let table = &config.lives.disease_share;
    (0..=OLDEST)
        .map(|age| table.iter().take_while(|&&(from, _)| from <= age as i64).last().map_or(0.0, |&(_, share)| share))
        .collect()
}

/// Which families are among the poorest quarter of people (0), the best-off
/// quarter (2) or between (1), by their `living`.
pub fn quarters_by_living(size: &[f64], living: &[f64]) -> Vec<u8> {
    let mut order: Vec<usize> = (0..size.len()).filter(|&h| size[h] > 0.0).collect();
    order.sort_unstable_by(|&a, &b| living[a].total_cmp(&living[b]).then(a.cmp(&b)));
    let total: f64 = order.iter().map(|&h| size[h]).sum();
    let mut group = vec![1; size.len()];
    let mut below = 0.0;
    for h in order {
        let middle = below + 0.5 * size[h];
        below += size[h];
        if middle < 0.25 * total {
            group[h] = 0;
        } else if middle >= 0.75 * total {
            group[h] = 2;
        }
    }
    group
}
