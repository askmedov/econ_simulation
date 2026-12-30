//! Crafts beyond the village's four (Python's `CraftsConfig`): iron for the
//! smiths' tools, salt that every family needs, pots fired where there is
//! clay and glazed with lead, and lead for the potters and the world beyond;
//! and the region's crafts sold beyond it at the border towns, where the
//! world beyond sells salt in its turn.
//!
//! A trade that needs a resource (`BusinessSpec.resource`) works only where
//! a place has it (`VillageConfig.resources`). What it makes is sold across
//! the region by merchants from the makers' stock: in each place at the
//! makers' price plus the way there (along the cheapest roads and routes,
//! with the carting and the merchants' margin at each leg), so a scarcity
//! shows where the good is made and its price reaches everywhere. The
//! carting and the margin go to the merchants of the buyer's market town.
//! A resource no place has is had by every place, and so is one off a map
//! with towns: there is nowhere to bring it from.

use crate::config::Config;
use crate::geography::Geography;
use crate::grid::{clip, div_or, Grid};
use crate::market::{by_village, Sale};

/// `config` with the crafts added, if they are enabled (and not already in),
/// and coal (see `coal`).
pub fn with_crafts(config: &Config) -> Config {
    crate::coal::with_coal(&with_trades(config))
}

fn with_trades(config: &Config) -> Config {
    let cc = &config.crafts;
    let mut c = config.clone();
    if !cc.enabled || cc.businesses.iter().all(|b| c.businesses.iter().any(|x| x.name == b.name)) {
        return c;
    }
    for product in &cc.products {
        if !c.products.iter().any(|p| p.name == product.name) {
            c.products.push(product.clone());
        }
    }
    for business in &cc.businesses {
        if !c.businesses.iter().any(|b| b.name == business.name) {
            c.businesses.push(business.clone());
        }
    }
    let tool = c.products[c.product_for("tool")].name.clone();
    for business in c.businesses.iter_mut().filter(|b| b.product == tool) {
        business.inputs = cc.smithing_inputs.clone();
    }
    // The comfort trades start with the hands families' spending gives them.
    let comfort: Vec<bool> =
        c.businesses.iter().map(|b| c.products[c.product_index(&b.product)].use_ == "comfort").collect();
    let hands: f64 = c.businesses.iter().zip(&comfort).filter(|(_, &is)| is).map(|(b, _)| b.initial_share).sum();
    for (b, _) in comfort.iter().enumerate().filter(|(_, &is)| is) {
        let share = comfort_share(&c, c.product_index(&c.businesses[b].product));
        c.businesses[b].initial_share = hands * share;
    }
    c
}

/// The share of what families spend on comforts that goes on comfort good
/// `p`: as `crafts.comforts` says, with the crafts enabled; all of it
/// without them (the village has the one).
pub fn comfort_share(config: &Config, p: usize) -> f64 {
    let cc = &config.crafts;
    if !cc.enabled || cc.comforts.is_empty() {
        return 1.0;
    }
    cc.comforts.iter().find(|(name, _)| *name == config.products[p].name).map_or(0.0, |&(_, share)| share)
}

/// Units of staple `p` a person needs a month (`crafts.staples`).
pub fn staple_need(config: &Config, p: usize) -> f64 {
    config.crafts.staples.iter().find(|(name, _)| *name == config.products[p].name).map_or(0.0, |&(_, need)| need)
}

/// The woods each place's trades burn from: a village's own, and a town's
/// own and its villages' (a town's kilns and salt pans burn wood from the
/// countryside around it). Per place, from the woods per place.
pub fn woods_around(woods: &[f64], geo: &Geography) -> Vec<f64> {
    let mut around = woods.to_vec();
    if geo.has_towns() {
        let to = geo.town_of();
        for v in (0..woods.len()).filter(|&v| !geo.town[v] && to[v] != v) {
            around[to[v]] += woods[v];
        }
    }
    around
}

/// The wood the trades `burned` (per place), taken from the woods they burn
/// from: a town's from its own and its villages', by what each holds.
pub fn spread_burned(burned: &[f64], woods: &[f64], geo: &Geography) -> Vec<f64> {
    if !geo.has_towns() {
        return burned.to_vec();
    }
    let to = geo.town_of();
    let around = woods_around(woods, geo);
    (0..burned.len())
        .map(|v| {
            if geo.town[v] {
                burned[v] * div_or(woods[v], around[v], 1.0)
            } else {
                let t = to[v];
                let town = if t != v && geo.town[t] { burned[t] * div_or(woods[v], around[t], 0.0) } else { 0.0 };
                burned[v] + town
            }
        })
        .collect()
}

/// Where each trade's resource is lacking (places x businesses): only on a
/// map with towns, and only for a resource some place has.
pub fn lacking(config: &Config, geo: &Geography) -> Vec<Vec<bool>> {
    let n = config.villages.len();
    let somewhere: Vec<bool> = config
        .businesses
        .iter()
        .map(|b| b.resource.as_ref().is_some_and(|r| config.villages.iter().any(|v| v.resources.contains(r))))
        .collect();
    (0..n)
        .map(|v| {
            config
                .businesses
                .iter()
                .enumerate()
                .map(|(b, spec)| {
                    geo.has_towns()
                        && somewhere[b]
                        && spec.resource.as_ref().is_some_and(|r| !config.villages[v].resources.contains(r))
                })
                .collect()
        })
        .collect()
}

/// Whether each product is made by a trade that needs a resource.
pub fn from_a_resource(config: &Config) -> Vec<bool> {
    let mut made = vec![false; config.products.len()];
    for business in config.businesses.iter().filter(|b| b.resource.is_some()) {
        made[config.product_index(&business.product)] = true;
    }
    made
}

/// Whether any trade lacks its resource anywhere.
pub fn any_lacking(lacking: &[Vec<bool>]) -> bool {
    lacking.iter().any(|row| row.iter().any(|&l| l))
}

/// Where each place lacking a good gets it from: the next place on the
/// cheapest way from where it is made, along a village's road to its market
/// town (and to the one it went to before that was founded) and the routes
/// between towns (found from the map, whenever it changes), and what
/// that leg costs (a share of the price: the carting, at most 0.9, and the
/// merchants' margin). A fixed line, so prices pass down it and never
/// round in a circle.
#[derive(Clone, Debug, PartialEq)]
pub struct SupplyLine {
    pub from: Vec<Option<usize>>,
    pub leg: Vec<f64>,
    /// The whole way's cost from the nearest maker (1 at a maker; infinite
    /// where it can't come from).
    pub way: Vec<f64>,
    /// The places that make it.
    pub makers: Vec<usize>,
    /// Places in order of their distance from where the good is made.
    pub order: Vec<usize>,
    /// The whole way's cost from the nearest border town, if the world
    /// beyond sells the good there.
    pub beyond: Option<Vec<f64>>,
}

/// The cheapest way to each place from the nearest of some others.
struct Ways {
    cost: Vec<f64>, // of the whole way: 1 at those others, infinite where none leads
    from: Vec<Option<usize>>,
    leg: Vec<f64>,
    order: Vec<usize>, // places by that cost
}

/// The cheapest ways from all `sources` at once along `legs` (whose costs
/// multiply) to every place that is `open`.
fn ways(legs: &[Vec<(usize, f64)>], sources: &[usize], open: impl Fn(usize) -> bool) -> Ways {
    let n = legs.len();
    let mut w = Ways { cost: vec![f64::INFINITY; n], from: vec![None; n], leg: vec![0.0; n], order: Vec::new() };
    let mut heap = std::collections::BinaryHeap::new();
    for &v in sources {
        w.cost[v] = 1.0;
        heap.push(std::cmp::Reverse((Ordered(1.0), v)));
    }
    let mut done = vec![false; n];
    while let Some(std::cmp::Reverse((Ordered(c), v))) = heap.pop() {
        if done[v] {
            continue;
        }
        done[v] = true;
        w.order.push(v);
        for &(u, l) in &legs[v] {
            if !done[u] && open(u) && c * l < w.cost[u] {
                w.cost[u] = c * l;
                w.from[u] = Some(v);
                w.leg[u] = l;
                heap.push(std::cmp::Reverse((Ordered(c * l), u)));
            }
        }
    }
    w
}

/// The supply line of each product made only where a resource is (None for
/// the rest, and for every product if no trade lacks its resource).
pub fn supply_lines(config: &Config, geo: &Geography, lacking: &[Vec<bool>]) -> Vec<Option<SupplyLine>> {
    let n = config.villages.len();
    let product_of = crate::economy::product_of(config);
    let margin = config.map.full_load_margin;
    let mut lines = vec![None; config.products.len()];
    for (b, &p) in product_of.iter().enumerate() {
        if !lacking.iter().any(|row| row[b]) {
            continue;
        }
        // The legs, each way: a village and its market town, and the routes.
        let carriage = config.products[p].carriage;
        let mut legs: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        let mut join = |a: usize, b: usize, way: f64, toll: f64| {
            let leg = (1.0 + (way * carriage + toll).min(0.9)) * (1.0 + margin);
            legs[a].push((b, leg));
            legs[b].push((a, leg));
        };
        for v in 0..n {
            let m = geo.market[v];
            if !geo.town[v] && m >= 0 && geo.transport[v].is_finite() {
                join(v, m as usize, geo.transport[v], geo.toll[v]);
            }
            if let Some((town, way)) = geo.went_to[v] {
                join(v, town, way, 0.0); // (an old town, which asks no toll)
            }
        }
        let r = &geo.routes;
        for k in 0..r.len() {
            join(r.a[k], r.b[k], r.cost[k], 0.0);
        }
        // From every place that makes it at once, through those that don't.
        let made_in = |v: usize| !lacking[v][b];
        let makers: Vec<usize> = (0..n).filter(|&v| made_in(v)).collect();
        let Ways { cost, from, leg, order } = ways(&legs, &makers, |u| !made_in(u));
        // And from the border towns, if the world beyond sells it.
        let imported = config.crafts.imports.iter().any(|(name, _)| *name == config.products[p].name);
        let beyond = imported.then(|| {
            let borders: Vec<usize> = (0..n).filter(|&v| geo.town[v] && geo.border[v]).collect();
            ways(&legs, &borders, |_| true).cost
        });
        lines[p] = Some(SupplyLine { from, leg, way: cost, makers, order, beyond });
    }
    lines
}

/// A cost that can be ordered (never NaN here).
#[derive(Clone, Copy, PartialEq)]
struct Ordered(f64);
impl Eq for Ordered {}
impl Ord for Ordered {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}
impl PartialOrd for Ordered {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The makers' price of a good: their prices, weighted by what each has in
/// stock; if none has any, by the `orders` each gets (by none without them).
pub fn makers_price(prices: &Grid, stock: &Grid, orders: Option<&Grid>, line: &SupplyLine, p: usize) -> f64 {
    let all = |g: &Grid| line.makers.iter().map(|&u| g.get(u, p).max(0.0)).sum::<f64>();
    let by = [Some(stock), orders].into_iter().flatten().find(|g| all(g) > 0.0);
    let weight = |u: usize| by.map_or(1.0, |g| g.get(u, p).max(0.0));
    let total: f64 = line.makers.iter().map(|&u| weight(u)).sum();
    line.makers.iter().map(|&u| prices.get(u, p) * weight(u)).sum::<f64>() / total.max(1e-12)
}

/// The `orders` merchants weigh the makers' prices by when none has stock:
/// none where they never mind the price (`crafts.cheaper_makers` of 0).
pub fn orders_seen<'a>(orders: &'a Grid, config: &Config) -> Option<&'a Grid> {
    (config.crafts.cheaper_makers > 0.0).then_some(orders)
}

/// What a unit of each product from the world beyond costs at a border town
/// (see `crafts.imports`; None: it isn't sold there), where grain costs
/// `outside` in an ordinary season.
pub fn prices_beyond(outside: f64, config: &Config) -> Vec<Option<f64>> {
    let landed = |rations: f64| rations * outside * (1.0 + config.town.outside_transport);
    let sold = |name: &str| config.crafts.imports.iter().find(|(good, _)| good == name);
    config.products.iter().map(|p| sold(&p.name).map(|&(_, rations)| landed(rations))).collect()
}

/// In each place lacking a good, its price (before any mark-up: it has
/// none of its own) is the makers' price, from `previous` prices and the
/// makers' `stock` and `orders`, times the way; or what it costs brought
/// from the world `beyond`, if that is less. Changes `prices`.
pub fn price_brought_in(
    prices: &mut Grid,
    previous: &Grid,
    stock: &Grid,
    orders: Option<&Grid>,
    lines: &[Option<SupplyLine>],
    beyond: &[Option<f64>],
) {
    for (p, line) in lines.iter().enumerate() {
        let Some(line) = line else { continue };
        let at_makers = makers_price(previous, stock, orders, line, p);
        for v in 0..prices.rows {
            let own = line.from[v].map(|_| at_makers * line.way[v]);
            let foreign = line.landed(v, beyond[p]).filter(|_| !line.is_maker(v));
            if let Some(price) = own.into_iter().chain(foreign).reduce(f64::min) {
                prices.set(v, p, price);
            }
        }
    }
}

impl SupplyLine {
    /// Whether place `v` makes the good itself.
    fn is_maker(&self, v: usize) -> bool {
        self.from[v].is_none() && self.way[v] == 1.0
    }

    /// What the good costs at place `v` brought in from the world beyond, at
    /// this `price` at the border towns (None: it isn't sold there, or no
    /// road leads here).
    fn landed(&self, v: usize, price: Option<f64>) -> Option<f64> {
        let way = self.beyond.as_ref()?[v];
        way.is_finite().then_some(price? * way)
    }

    /// The share of each place's orders that merchants bring from the world
    /// beyond, at this `price` at the border towns, where the region's makers
    /// ask `at_makers`: all of them once that is cheaper by `ramp`. Where the
    /// good is made they use their own.
    pub fn share_beyond(&self, price: Option<f64>, at_makers: f64, ramp: f64) -> Vec<f64> {
        (0..self.way.len())
            .map(|v| match self.landed(v, price).filter(|_| !self.is_maker(v)) {
                Some(_) if self.from[v].is_none() => 1.0, // (none of the region's reaches it)
                Some(foreign) => clip((at_makers * self.way[v] / foreign - 1.0) / ramp, 0.0, 1.0),
                None => 0.0,
            })
            .collect()
    }
}

/// How much merchants favour each maker of good `p` for its price: the
/// makers' usual price (the middle one) over its own, to the power
/// `crafts.cheaper_makers`. Per place, 1 where none is made.
pub fn favour(prices: &Grid, line: &SupplyLine, p: usize, config: &Config) -> Vec<f64> {
    let mut asked: Vec<f64> = line.makers.iter().map(|&u| prices.get(u, p)).collect();
    asked.sort_by(f64::total_cmp);
    let usual = asked.get(asked.len() / 2).copied().unwrap_or(1.0);
    let mut favour = vec![1.0; prices.rows];
    for &u in &line.makers {
        favour[u] = div_or(usual, prices.get(u, p), 1.0).powf(config.crafts.cheaper_makers);
    }
    favour
}

/// The region's orders for a good, `asked` in all, shared among its makers
/// by what each `can` make this month (at least a tenth of the makers'
/// mean, so an idle maker can start again) and how much merchants `favour`
/// it. Per place, 0 where none is made.
pub fn orders_to_makers(asked: f64, line: &SupplyLine, can: &[f64], favour: &[f64]) -> Vec<f64> {
    let mean_can = line.makers.iter().map(|&u| can[u].max(0.0)).sum::<f64>() / line.makers.len().max(1) as f64;
    let can_at = |u: usize| can[u].max(0.1 * mean_can).max(1e-12) * favour[u];
    let all_can: f64 = line.makers.iter().map(|&u| can_at(u)).sum();
    let mut orders = vec![0.0; can.len()];
    for &u in &line.makers {
        orders[u] = asked * can_at(u) / all_can;
    }
    orders
}

/// What the regional market in a good made only where a resource is came to.
pub struct Regional {
    pub sale: Sale,
    pub sold_by: Vec<f64>,   // units each maker sold, per place
    pub paid_to: Vec<f64>,   // coins each maker took, per place
    pub merchants: Vec<f64>, // coins to each town's merchants: the carting and their margin
    pub from_beyond: f64,    // units brought in from the world beyond
    pub to_beyond: f64,      // coins paid for them there
}

/// The regional market in a good made only where a resource is: merchants
/// sell it everywhere from the makers' stock, at each place's `prices`
/// (the makers' price plus the way). Buyers (`money`, `want`, `place`)
/// buy as in `market::buy`, each getting the same share of what they asked
/// for if the makers' stock runs short. Each maker sells its share by its
/// stock; it takes what its own place paid, and the makers' price for
/// what was sold elsewhere; the rest (the carting and the margin) goes to
/// the merchants of the buyer's market town. The orders go to the makers
/// by what each `can` make this month (at least a tenth of the makers'
/// mean, so an idle maker can start again) and how much merchants `favour`
/// it, not by their stock: a maker that ran out still has its customers.
/// Of what each place asks for, `beyond` (each place's share) comes from the
/// world beyond instead, bought at `price_beyond` at the border towns, and
/// never runs short. And what the makers' stock can't fill merchants bring
/// from there too, for whoever still has the coins for it at what it costs
/// there: a place needn't wait without salt for its makers' price to climb.
/// Takes the payments out of `money`.
#[allow(clippy::too_many_arguments)]
pub fn regional_market(
    money: &mut [f64],
    want: &[f64],
    place: &[u32],
    prices: &[f64],
    stock: &[f64],
    can: &[f64],
    favour: &[f64],
    line: &SupplyLine,
    at_makers: f64,
    beyond: &[f64],
    price_beyond: Option<f64>,
    geo: &Geography,
) -> Regional {
    let n = prices.len();
    let asked: Vec<f64> =
        (0..money.len()).map(|i| want[i].min(div_or(money[i], prices[place[i] as usize], 0.0)).max(0.0)).collect();
    let all_asked: f64 = (0..asked.len()).map(|i| asked[i] * (1.0 - beyond[place[i] as usize])).sum();
    let held: f64 = line.makers.iter().map(|&u| stock[u].max(0.0)).sum();
    let filled = 1.0f64.min(div_or(held, all_asked, 1.0));
    // (what a unit costs in each place if it is fetched from beyond)
    let fetched_at = |v: usize| line.landed(v, price_beyond).filter(|_| filled < 1.0);
    let mut bought = Vec::with_capacity(money.len());
    let mut spent = Vec::with_capacity(money.len());
    // Per place: units of the makers' and the coins paid for them, and the same from beyond.
    let (mut own, mut paid_for_own) = (vec![0.0; n], vec![0.0; n]);
    let (mut foreign, mut paid_for_foreign) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..money.len() {
        let v = place[i] as usize;
        let from_makers = asked[i] * (1.0 - beyond[v]) * filled;
        let mut from_beyond = asked[i] * beyond[v];
        let for_makers = (from_makers * prices[v]).min(money[i]);
        money[i] -= for_makers;
        let mut for_beyond = (from_beyond * prices[v]).min(money[i]);
        money[i] -= for_beyond;
        if let Some(price) = fetched_at(v) {
            let more = (asked[i] - from_makers - from_beyond).max(0.0).min(div_or(money[i], price, 0.0));
            let coins = (more * price).min(money[i]);
            money[i] -= coins;
            from_beyond += more;
            for_beyond += coins;
        }
        own[v] += from_makers;
        paid_for_own[v] += for_makers;
        foreign[v] += from_beyond;
        paid_for_foreign[v] += for_beyond;
        bought.push(from_makers + from_beyond);
        spent.push(for_makers + for_beyond);
    }
    let sold = by_village(&bought, place, n);
    // (what each place's buyers asked for; a maker's, its share of all asked)
    let mut demand = by_village(&asked, place, n);
    // What the makers take, what the world beyond does, and the merchants' part.
    let (mut to_makers, mut to_beyond) = (0.0, 0.0);
    let mut merchants = vec![0.0; n];
    for v in 0..n {
        let theirs = if line.is_maker(v) { paid_for_own[v] } else { (own[v] * at_makers).min(paid_for_own[v]) };
        let abroad = (foreign[v] * price_beyond.unwrap_or(0.0)).min(paid_for_foreign[v]);
        to_makers += theirs;
        to_beyond += abroad;
        let town = if geo.town[v] { v } else { geo.market[v].max(0) as usize };
        merchants[town] += paid_for_own[v] - theirs + (paid_for_foreign[v] - abroad);
    }
    let total_sold: f64 = own.iter().sum();
    let from_beyond = foreign.iter().sum();
    let orders = orders_to_makers(all_asked, line, can, favour);
    let mut sold_by = vec![0.0; n];
    let mut paid_to = vec![0.0; n];
    for &u in &line.makers {
        let share = if held > 0.0 { stock[u].max(0.0) / held } else { 1.0 / line.makers.len() as f64 };
        sold_by[u] = total_sold * share;
        paid_to[u] = to_makers * share;
        demand[u] = orders[u];
    }
    for (v, d) in demand.iter_mut().enumerate() {
        if line.from[v].is_none() && !line.is_maker(v) && beyond[v] == 0.0 {
            *d = 0.0; // (nowhere to bring it from)
        }
    }
    Regional { sale: Sale { bought, spent, sold, demand }, sold_by, paid_to, merchants, from_beyond, to_beyond }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{default_config, standard_region, Standard};

    #[test]
    fn the_crafts_add_the_ironworks_and_the_smiths_take_iron() {
        let c = with_crafts(&standard_region(Standard::HundredThousand));
        assert!(c.businesses.iter().any(|b| b.name == "ironworks" && b.resource.as_deref() == Some("iron")));
        assert!(c.products.iter().any(|p| p.name == "iron" && p.use_ == "material"));
        let smithing = c.businesses.iter().find(|b| b.name == "smithing").unwrap();
        assert!(smithing.inputs.iter().any(|(p, _)| p == "iron"));
        assert_eq!(with_crafts(&c), c, "adding them twice adds nothing");
        let mut off = default_config();
        off.crafts.enabled = false;
        assert_eq!(with_crafts(&off), off);
    }

    #[test]
    fn the_crafts_add_salt_pots_and_lead_and_the_comfort_trades_share_the_weavers_hands() {
        let base = standard_region(Standard::HundredThousand);
        let c = with_crafts(&base);
        for (trade, resource) in [("saltworks", "salt"), ("potting", "clay"), ("leadworks", "lead")] {
            let spec = c.businesses.iter().find(|b| b.name == trade).unwrap();
            assert_eq!(spec.resource.as_deref(), Some(resource));
            assert!(spec.woods > 0.0, "{trade} burns wood");
        }
        let salt = c.product_index("salt");
        assert_eq!(c.products[salt].use_, "staple");
        assert!(staple_need(&c, salt) > 0.0);
        let (cloth, pots) = (c.product_index("clothing"), c.product_index("pottery"));
        assert!((comfort_share(&c, cloth) + comfort_share(&c, pots) - 1.0).abs() < 1e-12);
        let weavers = base.businesses.iter().find(|b| b.name == "weaving").unwrap().initial_share;
        let share = |name: &str| c.businesses.iter().find(|b| b.name == name).unwrap().initial_share;
        assert!((share("weaving") - comfort_share(&c, cloth) * weavers).abs() < 1e-12);
        assert!((share("potting") - comfort_share(&c, pots) * weavers).abs() < 1e-12);
        let mut off = base.clone();
        off.crafts.enabled = false;
        assert_eq!(comfort_share(&off, cloth), 1.0, "without the crafts cloth is the one comfort");
    }

    #[test]
    fn a_towns_trades_burn_the_woods_of_its_countryside_by_what_each_holds() {
        let path = crate::config::configs_dir().join("regions").join("city3.json");
        let c = Config::from_file(path).unwrap();
        let geo = crate::geography::build(&c).unwrap();
        let n = c.villages.len();
        let woods: Vec<f64> = (0..n).map(|v| 100.0 + v as f64).collect();
        let around = woods_around(&woods, &geo);
        let town = (0..n).find(|&v| geo.town[v]).unwrap();
        let country: Vec<usize> = (0..n).filter(|&v| !geo.town[v] && geo.market[v] == town as i64).collect();
        assert!(!country.is_empty());
        let held = woods[town] + country.iter().map(|&v| woods[v]).sum::<f64>();
        assert!((around[town] - held).abs() < 1e-9);
        assert_eq!(around[country[0]], woods[country[0]], "a village burns its own");
        let mut burned = vec![0.0; n];
        burned[town] = 50.0;
        let cut = spread_burned(&burned, &woods, &geo);
        assert!((cut.iter().sum::<f64>() - 50.0).abs() < 1e-9, "all of it is cut somewhere");
        for &v in &country {
            assert!((cut[v] - 50.0 * woods[v] / held).abs() < 1e-9);
        }
    }

    #[test]
    fn only_the_places_without_iron_lack_it_and_a_village_off_the_map_has_its_own() {
        let c = with_crafts(&standard_region(Standard::HundredThousand));
        let geo = crate::geography::build(&c).unwrap();
        let lack = lacking(&c, &geo);
        let iron = c.businesses.iter().position(|b| b.name == "ironworks").unwrap();
        for (v, place) in c.villages.iter().enumerate() {
            assert_eq!(lack[v][iron], !place.resources.contains(&"iron".to_string()));
        }
        let village = with_crafts(&default_config());
        let geo = crate::geography::build(&village).unwrap();
        assert!(!any_lacking(&lacking(&village, &geo)));
    }

    fn iron_line(name: &str) -> (Config, Geography, SupplyLine) {
        line_of("iron", name)
    }

    /// The supply line of a `good` in one of the regions exported.
    fn line_of(good: &str, name: &str) -> (Config, Geography, SupplyLine) {
        let path = crate::config::configs_dir().join("regions").join(format!("{name}.json"));
        let c = with_crafts(&Config::from_file(path).unwrap());
        let geo = crate::geography::build(&c).unwrap();
        let lines = supply_lines(&c, &geo, &lacking(&c, &geo));
        let line = lines[c.product_index(good)].clone().expect("it is brought in");
        let from_resources: Vec<bool> = lines.iter().map(Option::is_some).collect();
        assert_eq!(from_resources, from_a_resource(&c), "a line for each good made where a resource is");
        (c, geo, line)
    }

    #[test]
    fn each_place_gets_iron_by_the_cheapest_way_from_a_maker_and_the_costs_multiply_along_it() {
        let (c, _, line) = iron_line("city3");
        let n = c.villages.len();
        let mut seen = vec![false; n];
        for &v in &line.order {
            match line.from[v] {
                None => assert!(line.makers.contains(&v) && line.way[v] == 1.0),
                Some(u) => {
                    assert!(seen[u], "{v} comes after {u}, where it gets its iron");
                    assert!(line.leg[v] > 1.0);
                    assert!((line.way[v] - line.way[u] * line.leg[v]).abs() < 1e-12);
                }
            }
            seen[v] = true;
        }
        assert_eq!(line.order.len(), n, "iron reaches every place");
    }

    #[test]
    fn the_regional_market_shares_a_short_stock_evenly_and_every_coin_paid_goes_to_a_maker_or_a_merchant() {
        let (c, geo, line) = iron_line("city3");
        let n = c.villages.len();
        let place: Vec<u32> = (0..n as u32).collect();
        let prices: Vec<f64> = line.way.iter().map(|w| 2.0 * w).collect();
        let want = vec![10.0; n];
        let mut stock = vec![0.0; n];
        let mut can = vec![0.0; n];
        for (k, &u) in line.makers.iter().enumerate() {
            stock[u] = 1.0 + k as f64;
            can[u] = 5.0;
        }
        let held: f64 = stock.iter().sum();
        let mut money = vec![1e6; n];
        let (like, home) = (vec![1.0; n], vec![0.0; n]);
        let r = regional_market(&mut money, &want, &place, &prices, &stock, &can, &like, &line, 2.0, &home, None, &geo);
        for i in 0..n {
            assert!((r.sale.bought[i] - 10.0 * held / (10.0 * n as f64)).abs() < 1e-9, "the same share for each");
            assert!((1e6 - money[i] - r.sale.spent[i]).abs() < 1e-6);
        }
        let paid: f64 = r.sale.spent.iter().sum();
        let taken: f64 = r.paid_to.iter().sum::<f64>() + r.merchants.iter().sum::<f64>();
        assert!((paid - taken).abs() < 1e-9 * paid);
        assert!((r.sold_by.iter().sum::<f64>() - held).abs() < 1e-9, "the makers sold all they had");
        for &u in &line.makers {
            assert!((r.sold_by[u] - stock[u]).abs() < 1e-9, "each by its stock");
        }
        assert!(r.merchants.iter().enumerate().all(|(v, &m)| m == 0.0 || geo.town[v]), "the merchants are in towns");
    }

    #[test]
    fn merchants_bring_salt_from_beyond_the_border_only_where_it_comes_cheaper_than_the_regions_own() {
        let (c, geo, line) = line_of("salt", "region100k");
        assert_eq!(iron_line("region100k").2.beyond, None, "the world sells no iron");
        let ways = line.beyond.clone().unwrap();
        for v in (0..c.villages.len()).filter(|&v| geo.town[v] && geo.border[v]) {
            assert_eq!(ways[v], 1.0);
        }
        let asked = |makers: f64| line.share_beyond(Some(0.5), makers, 0.1);
        let some = |s: &[f64]| s.iter().filter(|&&x| x > 0.0).count();
        assert_eq!(some(&asked(0.01)), 0, "nobody carts it in past cheap springs");
        assert_eq!(some(&line.share_beyond(None, 100.0, 0.1)), 0, "none is sold beyond");
        let dear = asked(100.0);
        for (v, &share) in dear.iter().enumerate() {
            assert_eq!(share, if line.makers.contains(&v) { 0.0 } else { 1.0 }, "those who boil it use their own");
        }
        // in between, those near the border turn to the world first
        let middling = asked(0.5);
        let (near, far): (Vec<usize>, Vec<usize>) = (0..ways.len())
            .filter(|v| !line.makers.contains(v))
            .partition(|&v| 0.5 * line.way[v] >= 0.5 * ways[v] * 1.1);
        assert!(!near.is_empty() && !far.is_empty());
        assert!(near.iter().all(|&v| middling[v] > 0.999) && far.iter().all(|&v| middling[v] < 1.0));
    }

    #[test]
    fn when_the_springs_run_dry_merchants_fetch_the_rest_from_beyond_for_whoever_has_the_coins() {
        let (_, geo, line) = line_of("salt", "region100k");
        let n = geo.town.len();
        // two families in each place: one with coins to spare, one with few
        let place: Vec<u32> = (0..n as u32).chain(0..n as u32).collect();
        let prices: Vec<f64> = line.way.iter().map(|w| 0.1 * w).collect();
        let want = vec![1.0; 2 * n];
        let mut money: Vec<f64> = (0..2 * n).map(|i| if i < n { 100.0 } else { 1.2 * prices[i - n] }).collect();
        let had: f64 = money.iter().sum();
        let mut stock = vec![0.0; n];
        for &u in &line.makers {
            stock[u] = 0.5 * n as f64 / line.makers.len() as f64; // a quarter of what is asked for
        }
        let (like, home) = (vec![1.0; n], vec![0.0; n]);
        let sell = |money: &mut [f64], beyond: Option<f64>| {
            regional_market(money, &want, &place, &prices, &stock, &stock, &like, &line, 0.1, &home, beyond, &geo)
        };
        let alone = sell(&mut money.clone(), None);
        assert!(alone.sale.bought.iter().all(|b| (b - 0.25).abs() < 1e-9), "a quarter each");
        let r = sell(&mut money, Some(1.0));
        assert!(r.sale.bought[..n].iter().all(|b| (b - 1.0).abs() < 1e-9), "all they need");
        assert!(r.sale.bought[n..].iter().all(|b| (0.25..0.9).contains(b)), "as far as their coins go");
        // every coin goes to a maker, a merchant or the world beyond, which gets its price
        let taken = r.paid_to.iter().chain(&r.merchants).sum::<f64>() + r.to_beyond;
        assert!((had - money.iter().sum::<f64>() - taken).abs() < 1e-9 * taken);
        assert!((r.to_beyond - r.from_beyond).abs() < 1e-9 * r.to_beyond);
        assert!((r.sale.sold.iter().sum::<f64>() - r.from_beyond - 0.5 * n as f64).abs() < 1e-6);
        assert!(r.merchants.iter().all(|&m| m >= -1e-9));
        // and the makers still have every order, so their price climbs
        let orders = |r: &Regional| line.makers.iter().map(|&u| r.sale.demand[u]).sum::<f64>();
        assert!((orders(&r) - orders(&alone)).abs() < 1e-9);
    }

    #[test]
    fn merchants_order_more_from_the_makers_who_ask_less_unless_they_never_mind_the_price() {
        let (mut c, _, line) = iron_line("region20");
        let n = c.villages.len();
        let (first, last) = (line.makers[0], *line.makers.last().unwrap());
        assert_ne!(first, last, "two makers at least");
        let mut prices = Grid::new(n, 1, 2.0);
        prices.set(first, 0, 1.0);
        prices.set(last, 0, 20.0);
        let can = vec![5.0; n];
        let orders = |c: &Config| orders_to_makers(100.0, &line, &can, &favour(&prices, &line, 0, c));
        c.crafts.cheaper_makers = 1.0;
        let weighed = orders(&c);
        assert!((weighed[first] / weighed[last] - 20.0).abs() < 1e-9, "twenty times the price, a twentieth the orders");
        assert!((weighed.iter().sum::<f64>() - 100.0).abs() < 1e-9, "every order goes to a maker");
        c.crafts.cheaper_makers = 0.0;
        let blind = orders(&c);
        assert_eq!(blind[first], blind[last], "by what each can make alone");
        // With nobody's stock to go by, the makers' price is that of the orders.
        let seen = Grid { data: weighed.clone(), ..prices.clone() };
        let none = Grid::zeros(n, 1);
        let paid = weighed.iter().zip(&prices.data).map(|(o, p)| o * p).sum::<f64>() / 100.0;
        assert!((makers_price(&prices, &none, Some(&seen), &line, 0) - paid).abs() < 1e-9);
        assert!(makers_price(&prices, &none, None, &line, 0) > paid, "the dear makers count as much as the rest");
    }
}
