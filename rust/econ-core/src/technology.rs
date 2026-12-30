//! Better ways of working: thought up, taken up and spread.
//!
//! Each trade in each place works at a level of technique, 1 being England
//! around 1300; what its workers make, and so what its goods fairly cost,
//! follows it. Each month the workers of a trade may find a better way.
//! How likely that is, and how fast a place takes up the ways its
//! neighbours found, depends on how readily its people learn: how many can
//! read, how sharp a childhood's health (less the fevers and foul water of
//! the place, and the ale drunk instead of water) has left them, and how
//! open their culture is to new ways. Literacy follows schooling, which
//! towns, councils and families with coins to spare pay for and hunger
//! takes children from; openness grows as more people read; and families
//! who read have fewer children, so that more output need not all go to
//! feeding more people. (See Python's `TechnologyConfig`.)

use crate::config::{Config, TechnologyConfig};
use crate::geography::Geography;
use crate::grid::Grid;
use crate::rng::PlaceLuck;

/// What each place knows and how readily it learns.
#[derive(Debug, Clone)]
pub struct Knowledge {
    /// Level of technique (places x businesses), 1 = England around 1300.
    pub technique: Grid,
    /// Share of the grown who can read, per place.
    pub literacy: Vec<f64>,
    /// Children's health (0-1), averaged over a childhood, per place.
    pub childhood: Vec<f64>,
    /// Openness to new ways (0-1), per place.
    pub openness: Vec<f64>,
    /// The technique of the world beyond, where people could go or come from.
    pub outside: f64,
}

/// A better way found this month.
#[derive(Debug, Clone, PartialEq)]
pub struct Invention {
    pub place: usize,
    pub business: usize,
    /// Its share added to the place's level (0.03: three percent more).
    pub gain: f64,
}

/// What a month gives the people of each place to learn with.
pub struct Month<'a> {
    /// Workers in each business (places x businesses).
    pub workers: &'a Grid,
    /// The health (0-100) of each place's children this month; `None` where
    /// it has none.
    pub child_health: &'a [Option<f64>],
    pub is_town: &'a [bool],
    pub council: &'a [bool],
    /// Families' coins a head, in months of a grown-up's necessities.
    pub means: &'a [f64],
    /// Share of each place's people who ate well this month.
    pub fed: &'a [f64],
    /// The council's healers against their full number (0-1).
    pub care: &'a [f64],
    /// The burden of disease on each place (0-1).
    pub burden: &'a [f64],
}

impl Knowledge {
    /// The start: every trade at `initial_level`, literacy as in the
    /// countryside or the towns, children's health as it is now.
    pub fn start(n: usize, nb: usize, is_town: &[bool], child_health: &[Option<f64>], config: &Config) -> Knowledge {
        let cfg = &config.technology;
        Knowledge {
            technique: Grid::new(n, nb, cfg.initial_level),
            literacy: (0..n).map(|v| if is_town[v] { cfg.town_literacy } else { cfg.village_literacy }).collect(),
            childhood: (0..n).map(|v| child_health[v].map_or(1.0, |h| h / 100.0)).collect(),
            openness: vec![cfg.openness; n],
            outside: cfg.initial_level,
        }
    }

    /// One place more, which knows nothing until people come (see `learn_from`).
    pub fn add_place(&mut self) {
        let Knowledge { technique, literacy, childhood, openness, outside: _ } = self;
        technique.push_row(0.0);
        [literacy, childhood, openness].into_iter().for_each(|x| x.push(0.0));
    }

    /// Place `v` knows and thinks as the people of place `from` do.
    pub fn learn_from(&mut self, from: usize, v: usize) {
        let Knowledge { technique, literacy, childhood, openness, outside: _ } = self;
        technique.copy_row(from, v);
        [literacy, childhood, openness].into_iter().for_each(|x| x[v] = x[from]);
    }

    /// How sharp a childhood's health, the place's diseases and its drink
    /// leave the grown (0-1).
    pub fn sharpness(&self, burden: &[f64], care: &[f64], config: &Config) -> Vec<f64> {
        let cfg = &config.technology;
        let sober = sobriety(cfg);
        (0..self.childhood.len())
            .map(|v| {
                let burden = burden[v] * (1.0 - cfg.healer_relief * care[v].clamp(0.0, 1.0));
                (self.childhood[v] * (1.0 - burden)).clamp(0.0, 1.0).powf(cfg.health_response) * sober
            })
            .collect()
    }

    /// How readily each place's workers think up and take up new ways, 0-1:
    /// 1 if all read, are sharp and sober, and welcome new ways.
    pub fn learning(&self, burden: &[f64], care: &[f64], config: &Config) -> Vec<f64> {
        let cfg = &config.technology;
        let sharp = self.sharpness(burden, care, config);
        (0..self.literacy.len())
            .map(|v| {
                let reading = (1.0 - self.literacy[v] + self.literacy[v] * cfg.literate_weight) / cfg.literate_weight;
                reading * sharp[v] * self.openness[v]
            })
            .collect()
    }

    /// Each place's level, weighted by its workers (its level where nobody
    /// works).
    pub fn level(&self, workers: &Grid) -> Vec<f64> {
        (0..self.technique.rows)
            .map(|v| {
                let (row, at) = (self.technique.row(v), workers.row(v));
                let total: f64 = at.iter().sum();
                if total > 0.0 {
                    row.iter().zip(at).map(|(t, w)| t * w).sum::<f64>() / total
                } else {
                    row.iter().sum::<f64>() / row.len().max(1) as f64
                }
            })
            .collect()
    }
}

/// The average health (0-100) of each place's children (under 15); `None`
/// where there are none.
pub fn child_health(population: &crate::population::Population, n: usize) -> Vec<Option<f64>> {
    let (mut sum, mut count) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..population.len() {
        if population.age_months[i] < 15 * 12 {
            let v = population.location[i] as usize;
            let c = population.count[i] as f64;
            sum[v] += population.health[i] * c;
            count[v] += c;
        }
    }
    (0..n).map(|v| (count[v] > 0.0).then(|| sum[v] / count[v])).collect()
}

/// Each place's fertility, given its `usual` (events' multiplier): a
/// family who reads has `literate_births` times the children (they marry
/// later and space their children, and put more into each).
pub fn fertility(usual: &[f64], literacy: &[f64], cfg: &TechnologyConfig) -> Vec<f64> {
    usual.iter().zip(literacy).map(|(f, l)| f * (1.0 - l * (1.0 - cfg.literate_births))).collect()
}

/// How much of their wits the drink leaves people (1: none taken).
pub fn sobriety(cfg: &TechnologyConfig) -> f64 {
    (1.0 - cfg.ale_share * cfg.ale_dulling).clamp(0.0, 1.0)
}

/// The share of children taught to read in each place.
pub fn schooling(month: &Month, config: &Config) -> Vec<f64> {
    let cfg = &config.technology;
    (0..month.is_town.len())
        .map(|v| {
            let town = if month.is_town[v] { cfg.town_schooling } else { 1.0 };
            let council = if month.council[v] { cfg.council_schooling } else { 1.0 };
            let means = (month.means[v] / cfg.means_months).max(0.0).sqrt().min(2.0);
            (cfg.schooling * town * council * means * month.fed[v].clamp(0.0, 1.0)).min(0.95)
        })
        .collect()
}

/// A month: literacy, children's health and openness move; the workers of
/// each trade may find a better way; and better ways spread. Returns what
/// was found.
pub fn advance(
    knowledge: &mut Knowledge,
    month: &Month,
    geo: &Geography,
    config: &Config,
    luck: &mut PlaceLuck,
) -> Vec<Invention> {
    let cfg = &config.technology;
    let n = knowledge.literacy.len();
    knowledge.outside *= (1.0 + cfg.outside_growth).powf(1.0 / 12.0);
    // Children's health, literacy and openness drift toward this month's.
    let taught = schooling(month, config);
    for v in 0..n {
        if let Some(h) = month.child_health[v] {
            knowledge.childhood[v] += (h / 100.0 - knowledge.childhood[v]) / cfg.childhood_months.max(1.0);
        }
        knowledge.literacy[v] += (taught[v] - knowledge.literacy[v]) / cfg.generation_months.max(1.0);
        let open = (cfg.openness + cfg.literate_openness * knowledge.literacy[v] * (1.0 - cfg.openness)).min(1.0);
        knowledge.openness[v] += (open - knowledge.openness[v]) / cfg.culture_months.max(1.0);
    }
    let learning = knowledge.learning(month.burden, month.care, config);
    // The ways each place could learn from: the best its market area knows
    // (a town's also its neighbouring towns', a border town's the world's),
    // as they stood this month.
    let best = best_known(&knowledge.technique, geo, knowledge.outside);
    let nb = knowledge.technique.cols;
    let mut found = Vec::new();
    for v in 0..n {
        for b in 0..nb {
            // (one draw for each trade in each place, every month)
            let chance = 1.0 - (-cfg.invention_rate * month.workers.get(v, b) / 1000.0 * learning[v]).exp();
            let rng = luck.at(v);
            let lucky = rng.random();
            // (the easy ideas are found first: the further a trade has come,
            // the less the next one adds)
            let level = knowledge.technique.get(v, b).max(1e-9);
            let gain = cfg.step * rng.uniform(0.5, 1.5) / level.powf(cfg.harder_to_find);
            if lucky < chance {
                *knowledge.technique.at(v, b) *= 1.0 + gain;
                found.push(Invention { place: v, business: b, gain });
            }
        }
    }
    let take_up: Vec<f64> = learning.iter().map(|l| (cfg.diffusion * l).clamp(0.0, 1.0)).collect();
    for v in 0..n {
        for b in 0..nb {
            let gap = best.get(v, b) - knowledge.technique.get(v, b);
            if gap > 0.0 {
                *knowledge.technique.at(v, b) += take_up[v] * gap;
            }
        }
    }
    found
}

/// The best level of each trade a place can see: in its market area (the
/// town and the villages that trade with it), for a town also in the
/// towns its roads reach, and for a town that trades beyond the region
/// the world's (`outside`). Places that went to another town before a
/// nearer one was founded still see, and are seen, there. A place off any
/// map sees its own and the world's, through a market town outside.
pub fn best_known(technique: &Grid, geo: &Geography, outside: f64) -> Grid {
    let (n, nb) = (technique.rows, technique.cols);
    if !geo.has_towns() {
        return technique.map(|t| t.max(outside));
    }
    let town_of = geo.town_of();
    let mut area = Grid::new(n, nb, 0.0); // the best in each town's market area
    let went_to = |v: usize| geo.went_to[v].map(|(town, _)| town);
    for v in 0..n {
        for t in std::iter::once(town_of[v]).chain(went_to(v)) {
            for b in 0..nb {
                *area.at(t, b) = area.get(t, b).max(technique.get(v, b));
            }
        }
    }
    let mut seen = area.clone();
    let r = &geo.routes;
    for k in 0..r.len() {
        let (a, b) = (r.a[k], r.b[k]);
        for p in 0..nb {
            *seen.at(a, p) = seen.get(a, p).max(area.get(b, p));
            *seen.at(b, p) = seen.get(b, p).max(area.get(a, p));
        }
    }
    let mut best = Grid::new(n, nb, 0.0);
    for v in 0..n {
        let source = if geo.town[v] { &seen } else { &area };
        let beyond = if geo.border[v] { outside } else { 0.0 };
        for b in 0..nb {
            let there = went_to(v).map_or(0.0, |t| area.get(t, b));
            best.set(v, b, source.get(town_of[v], b).max(technique.get(v, b)).max(beyond).max(there));
        }
    }
    best
}
