//! Coal: another fuel, for when the woods run short (Python's `CoalConfig`).
//!
//! Where there is a seam colliers dig coal, and merchants sell it across
//! the region from the pits, as they do iron and salt (see `crafts`). A
//! unit gives the heat of a unit of firewood, so each fire weighs the two
//! prices. A trade's fires turn to coal once the trade knows how, homes'
//! once they have chimneys, more slowly, and only where it is much the
//! cheaper, for its smoke. What burns coal needs that much less wood: the
//! woods are cut less, and the trades that cut their own wood no longer
//! lose days to thin woods. The deeper the pits get, the less a day in
//! them brings up.

use crate::config::{BusinessSpec, Config};
use crate::economy::Needs;
use crate::geography::Geography;
use crate::grid::{div_or, Grid, Grid3};

/// Who digs coal and who burns it, per place.
#[derive(Clone, Debug, PartialEq)]
pub struct Coal {
    /// The good, and the trade that digs it.
    pub product: usize,
    pub collieries: usize,
    /// Share of homes' heat that comes from coal, as their hearths are built.
    pub homes: Vec<f64>,
    /// Share of each trade's fires built for coal (places x businesses).
    pub fires: Grid,
    /// Of all its fires, the share the coal each trade holds can feed this
    /// month (the rest burn wood).
    pub burning: Grid,
    /// Coal dug since the start.
    pub dug: Vec<f64>,
    firewood: usize,
    /// Heat each trade needs for a unit it makes, in units of firewood
    /// (bought, or cut by its own workers).
    heat: Vec<f64>,
    /// The level of technique at which each trade can burn coal (never: infinite).
    knows_at: Vec<f64>,
    /// Coal close under the surface.
    easy: Vec<f64>,
}

/// `config` with coal added, if it is enabled (and not already in), as the
/// region's other crafts are, and some place of a map with market towns has
/// a seam.
pub fn with_coal(config: &Config) -> Config {
    let mut c = config.clone();
    let spec = &config.coal;
    let seam =
        |b: &BusinessSpec| b.resource.as_ref().is_some_and(|r| c.villages.iter().any(|v| v.resources.contains(r)));
    let has_towns = config.map.enabled && config.villages.iter().any(|v| v.kind == "town");
    if !spec.enabled
        || !config.crafts.enabled
        || !has_towns
        || !seam(&spec.business)
        || config.businesses.iter().any(|b| b.name == spec.business.name)
    {
        return c;
    }
    c.products.push(spec.product.clone());
    c.businesses.push(spec.business.clone());
    c
}

impl Coal {
    /// Coal as a run starts, if `config` has it (see `with_coal`): what
    /// burns it is settled at the starting `prices` and the `level` of each
    /// place's technique.
    pub fn start(config: &Config, geo: &Geography, land: &[f64], prices: &Grid, level: &[f64]) -> Option<Coal> {
        let spec = &config.coal;
        let collieries = config.businesses.iter().position(|b| b.name == spec.business.name)?;
        let firewood = config.product_for("heating");
        let bought = crate::economy::input_needs(config);
        let (n, nb) = (land.len(), config.businesses.len());
        // (a town whose villages have a seam digs it on their land)
        let mut around = land.to_vec();
        let to = geo.town_of();
        for v in (0..n).filter(|&v| !geo.town[v] && to[v] != v) {
            around[to[v]] += land[v];
        }
        let knows_at = |b: &BusinessSpec| {
            spec.trades.iter().find(|(name, _)| *name == b.name).map_or(f64::INFINITY, |&(_, level)| level)
        };
        let mut coal = Coal {
            product: config.product_index(&spec.product.name),
            collieries,
            homes: vec![0.0; n],
            fires: Grid::zeros(n, nb),
            burning: Grid::zeros(n, nb),
            dug: vec![0.0; n],
            firewood,
            heat: config.businesses.iter().enumerate().map(|(b, s)| bought.get(b, firewood) + s.woods).collect(),
            knows_at: config.businesses.iter().map(knows_at).collect(),
            easy: around.iter().map(|l| spec.easy_coal * l).collect(),
        };
        for v in 0..n {
            coal.homes[v] = coal.homes_would(prices, level, v, config);
            for b in 0..nb {
                coal.fires.set(v, b, coal.trade_would(prices, level, v, b, config));
            }
        }
        coal.burning = coal.fires.clone();
        Some(coal)
    }

    /// One place more, without a pit.
    pub fn add_place(&mut self) {
        self.fires.push_row(0.0);
        self.burning.push_row(0.0);
        [&mut self.homes, &mut self.dug, &mut self.easy].into_iter().for_each(|x| x.push(0.0));
    }

    /// Place `v` builds its hearths and fires as place `from` does.
    pub fn build_as(&mut self, from: usize, v: usize) {
        self.fires.copy_row(from, v);
        self.burning.copy_row(from, v);
        self.homes[v] = self.homes[from];
    }

    /// The share of fires that burn coal where all have had time to turn to
    /// what the prices make worth while: half where a unit of coal, taken to
    /// cost `dearer` times its price, costs as much as one of firewood.
    fn worth_while(&self, prices: &Grid, v: usize, dearer: f64, config: &Config) -> f64 {
        let ratio = div_or(dearer * prices.get(v, self.product), prices.get(v, self.firewood), f64::INFINITY);
        1.0 / (1.0 + ratio.powf(config.coal.response))
    }

    fn trade_would(&self, prices: &Grid, level: &[f64], v: usize, b: usize, config: &Config) -> f64 {
        if self.heat[b] > 0.0 && level[v] >= self.knows_at[b] {
            self.worth_while(prices, v, 1.0, config)
        } else {
            0.0
        }
    }

    fn homes_would(&self, prices: &Grid, level: &[f64], v: usize, config: &Config) -> f64 {
        if level[v] >= config.coal.chimneys {
            self.worth_while(prices, v, config.coal.smoke, config)
        } else {
            0.0
        }
    }

    /// How far a day in the pits goes against one at the outcrop: less the
    /// deeper they have been dug.
    pub fn depth(&self, config: &Config) -> Vec<f64> {
        self.dug
            .iter()
            .zip(&self.easy)
            .map(|(&dug, &easy)| (1.0 + div_or(dug, easy, 0.0)).powf(-config.coal.depth_exponent))
            .collect()
    }

    /// What each trade needs for a unit it makes: its `usual` supplies, with
    /// coal for the fires built for it (`to_buy`) or for those it can feed
    /// this month, and firewood for the rest.
    pub fn needs(&self, usual: &Grid, to_buy: bool) -> Needs {
        let on_coal = if to_buy { &self.fires } else { &self.burning };
        let here = (0..on_coal.rows)
            .map(|v| {
                let mut needs = usual.clone();
                for b in (0..needs.rows).filter(|&b| self.heat[b] > 0.0) {
                    needs.set(b, self.product, self.heat[b] * on_coal.get(v, b));
                    needs.set(b, self.firewood, usual.get(b, self.firewood) * (1.0 - self.burning.get(v, b)));
                }
                needs
            })
            .collect();
        Needs::by_place(usual.clone(), here)
    }

    /// What a unit of heat costs a home in each place, by what its hearths burn.
    pub fn home_heat_price(&self, prices: &Grid) -> Vec<f64> {
        (0..prices.rows)
            .map(|v| {
                let coal = if self.homes[v] > 0.0 { self.homes[v] * prices.get(v, self.product) } else { 0.0 };
                (1.0 - self.homes[v]) * prices.get(v, self.firewood) + coal
            })
            .collect()
    }

    /// A month goes by: the pits get deeper by what was `dug`, and fires
    /// turn toward what is worth burning. Each trade can feed as many coal
    /// fires next month as the coal among its `supplies` lasts for, making
    /// all it `could` this month.
    pub fn month(
        &mut self,
        dug: &[f64],
        prices: &Grid,
        level: &[f64],
        supplies: &Grid3,
        could: &Grid,
        config: &Config,
    ) {
        let spec = &config.coal;
        for v in 0..self.homes.len() {
            self.dug[v] += dug[v];
            let target = self.homes_would(prices, level, v, config);
            self.homes[v] += (target - self.homes[v]) / spec.home_months;
            for b in (0..self.heat.len()).filter(|&b| self.heat[b] > 0.0) {
                let target = self.trade_would(prices, level, v, b, config);
                let fires = self.fires.get(v, b);
                let fires = fires + (target - fires) / spec.trade_months;
                self.fires.set(v, b, fires);
                let lasts = div_or(supplies.get(v, b, self.product), self.heat[b] * could.get(v, b), fires);
                self.burning.set(v, b, fires.min(lasts));
            }
        }
    }

    /// Units of coal the trades burned making `made`.
    pub fn burned(&self, made: &Grid) -> f64 {
        (0..made.rows)
            .map(|v| {
                (0..made.cols)
                    .filter(|&b| self.heat[b] > 0.0)
                    .map(|b| made.get(v, b) * self.heat[b] * self.burning.get(v, b))
                    .sum::<f64>()
            })
            .sum()
    }

    /// All the heat the trades needed to make `made`, in units of firewood.
    pub fn heat_needed(&self, made: &Grid) -> f64 {
        (0..made.rows).map(|v| (0..made.cols).map(|b| made.get(v, b) * self.heat[b]).sum::<f64>()).sum()
    }
}
