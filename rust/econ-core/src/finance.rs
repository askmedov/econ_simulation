//! Moneylenders in the market towns, and an interest rate that moves
//! (Python's `FinanceConfig`; Rust only).
//!
//! A village's own lenders are its families with coins to spare (see
//! `credit`). In a bad year everyone there is short at once, and their
//! spare coins are gone when they are most wanted. A town's merchants lend
//! too: to the families of the town and of the villages that market there,
//! for what no neighbour will lend. They start with part of the coins the
//! town's richest families hold, and they hold claims on each place's
//! borrowers, so every repayment, loss and decree there is shared between
//! the neighbours who lent and the town's lenders by their claims. For a
//! debt a borrower can't pay they take land, and hold it as absentee
//! landlords: the village's families farm it, the land's share of its
//! harvest comes to them as grain, which they sell to their town's grain
//! dealers, and month by month they sell the land on to families with
//! coins to spare. They live on their profits, paying townsfolk. When a
//! nearer market town is founded, those who lend to the villages that will
//! trade there move to it, and its own richest families lend beside them.
//!
//! Each place's interest rate follows the borrowing asked there against
//! the coins on offer to lend there (its families' and its town lenders'),
//! both averaged over `rate_months`: the usual rate when they match,
//! higher when borrowers ask for more, lower when coins go begging.

use crate::config::Config;
use crate::geography::Geography;
use crate::grid::div_or;
use crate::households::Households;
use crate::market::by_village;

/// The towns' lenders, and what each place asks of them and is offered.
#[derive(Clone, Debug, Default)]
pub struct Lenders {
    /// Per place: the town whose lenders lend there (-1: none).
    pub town: Vec<i64>,
    /// Per place: the purse of a town's lenders (nothing elsewhere).
    pub cash: Vec<f64>,
    /// Per place: what a town's lenders started with.
    pub capital: Vec<f64>,
    /// Per place: what its borrowers owe its town's lenders.
    pub claims: Vec<f64>,
    /// Per place: borrowing asked a month, averaged over `rate_months`.
    pub asked: Vec<f64>,
    /// Per place: coins on offer to lend a month, averaged likewise.
    pub offered: Vec<f64>,
    /// Per place: plots they took for debts there and hold.
    pub land: Vec<f64>,
    /// Per place: rations of their land's harvest not yet sold in town.
    pub barn: Vec<f64>,
    /// This month's coins lent, repaid to them, lost by them (written off or
    /// cancelled) and spent by them, plots taken and sold, and rations their
    /// land brought them, over all towns.
    pub flows: Flows,
}

/// A month's coins through the towns' lenders.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flows {
    pub lent: f64,
    pub repaid: f64,
    pub lost: f64,
    pub spent: f64,
    pub land_taken: f64,
    pub land_sold: f64,
    pub rent: f64,
}

impl Lenders {
    /// No town lenders (and no averages yet).
    pub fn none(n: usize) -> Lenders {
        Lenders {
            town: vec![-1; n],
            cash: vec![0.0; n],
            capital: vec![0.0; n],
            claims: vec![0.0; n],
            asked: vec![0.0; n],
            offered: vec![0.0; n],
            land: vec![0.0; n],
            barn: vec![0.0; n],
            flows: Flows::default(),
        }
    }

    /// One place more, which trades with market town `market` (-1: none);
    /// its people owe the lenders there nothing yet.
    pub fn add_place(&mut self, market: i64) {
        let lend_there = market >= 0 && self.town.get(market as usize) == Some(&market);
        let Lenders { town, cash, capital, claims, asked, offered, land, barn, flows: _ } = self;
        town.push(if lend_there { market } else { -1 });
        [cash, capital, claims, asked, offered, land, barn].into_iter().for_each(|x| x.push(0.0));
    }

    /// The lenders at the start: in each market town, the richest fifth of
    /// its families (by their coins, at least one) put `capital_share` of
    /// their coins into lending. Without towns, or with finance off, none.
    pub fn start(households: &mut Households, geo: &Geography, config: &Config) -> Lenders {
        let n = geo.x.len();
        let mut lenders = Lenders::none(n);
        if !config.finance.enabled || !geo.has_towns() {
            return lenders;
        }
        for v in 0..n {
            let m = geo.market[v];
            if m >= 0 && geo.town[m as usize] {
                lenders.town[v] = m;
            }
        }
        let mut families: Vec<Vec<usize>> = vec![Vec::new(); n];
        for h in 0..households.len() {
            let v = households.location[h] as usize;
            if geo.town[v] && households.money[h] > 0.0 {
                families[v].push(h);
            }
        }
        families.into_iter().enumerate().for_each(|(t, list)| lenders.put_in(t, list, households, config));
        lenders
    }

    /// The richest fifth of the `families` with coins in town `t` put
    /// `capital_share` of them into lending.
    fn put_in(&mut self, t: usize, mut families: Vec<usize>, households: &mut Households, config: &Config) {
        families.sort_by(|&a, &b| households.money[b].total_cmp(&households.money[a]));
        for &h in families.iter().take(families.len().div_ceil(5)) {
            let put = config.finance.capital_share * households.money[h];
            households.money[h] -= put;
            self.cash[t] += put;
            self.capital[t] += put;
        }
    }

    /// The new market town `place` gets lenders of its own. Those who lend
    /// to the villages that will trade there (`coming`) follow them, with
    /// what they are owed and the land they hold there, and with as much of
    /// their old town's purse as those villages are of the `people` it
    /// serves; and the richest of the town's founders lend beside them.
    pub fn open(
        &mut self,
        place: usize,
        coming: &[usize],
        people: &[f64],
        households: &mut Households,
        config: &Config,
    ) {
        if !self.any() {
            return;
        }
        let n = self.town.len();
        let (mut serves, mut owns) = (vec![0.0; n], self.cash.clone());
        for v in (0..n).filter(|&v| self.town[v] >= 0) {
            serves[self.town[v] as usize] += people[v];
            owns[self.town[v] as usize] += self.claims[v];
        }
        let (mut served, mut owed) = (vec![0.0; n], vec![0.0; n]); // (in the villages, from each old town)
        for &v in coming.iter().filter(|&&v| self.town[v] >= 0) {
            served[self.town[v] as usize] += people[v];
            owed[self.town[v] as usize] += self.claims[v];
        }
        for t in 0..n {
            let coins = div_or(served[t], serves[t], 0.0) * self.cash[t].max(0.0);
            // (their profits are what they own beyond their starting
            // capital, so as much of that comes as of all they own)
            let capital = div_or(coins + owed[t], owns[t], 0.0).min(1.0) * self.capital[t];
            self.cash[t] -= coins;
            self.cash[place] += coins;
            self.capital[t] -= capital;
            self.capital[place] += capital;
        }
        coming.iter().chain([&place]).for_each(|&v| self.town[v] = place as i64);
        let founders =
            (0..households.len()).filter(|&h| households.location[h] as usize == place && households.money[h] > 0.0);
        self.put_in(place, founders.collect(), households, config);
    }

    /// Whether any place has town lenders.
    pub fn any(&self) -> bool {
        self.town.iter().any(|&t| t >= 0)
    }

    /// Each place's share of its debts owed to its own families (by their
    /// `local` claims), the rest to its town's lenders: 1 without them.
    pub fn local_share(&self, local: &[f64]) -> Vec<f64> {
        (0..local.len())
            .map(|v| if self.claims[v] > 0.0 { div_or(local[v], local[v] + self.claims[v], 1.0) } else { 1.0 })
            .collect()
    }

    /// What each town's lenders may lend in a month: `lend_share` of their purse.
    fn budget(&self, config: &Config) -> Vec<f64> {
        self.cash.iter().map(|c| config.finance.lend_share * c.max(0.0)).collect()
    }

    /// What the town's lenders offer each place this month: the borrowing
    /// its neighbours can't meet (`unmet`), shared among the places of the
    /// town by it as far as their budget goes.
    pub fn offers(&self, unmet: &[f64], config: &Config) -> Vec<f64> {
        let n = unmet.len();
        let budget = self.budget(config);
        let mut wanted = vec![0.0; n];
        for v in 0..n {
            if self.town[v] >= 0 {
                wanted[self.town[v] as usize] += unmet[v].max(0.0);
            }
        }
        (0..n)
            .map(|v| {
                let t = self.town[v];
                if t < 0 || unmet[v] <= 0.0 {
                    return 0.0;
                }
                let t = t as usize;
                unmet[v].min(budget[t] * unmet[v] / wanted[t])
            })
            .collect()
    }

    /// The coins the town's lenders could lend each place in a month (their
    /// budget shared by `people`), for the interest rate.
    pub fn could_lend(&self, people: &[f64], config: &Config) -> Vec<f64> {
        let n = people.len();
        let budget = self.budget(config);
        let mut served = vec![0.0; n];
        for v in 0..n {
            if self.town[v] >= 0 {
                served[self.town[v] as usize] += people[v];
            }
        }
        (0..n)
            .map(|v| match self.town[v] {
                t if t >= 0 => div_or(budget[t as usize] * people[v], served[t as usize], 0.0),
                _ => 0.0,
            })
            .collect()
    }

    /// Coins lent to each place's borrowers: out of the town's purse, into
    /// its claims there.
    pub fn lend(&mut self, given: &[f64]) {
        for (v, &g) in given.iter().enumerate() {
            if g > 0.0 {
                self.cash[self.town[v] as usize] -= g;
                self.claims[v] += g;
                self.flows.lent += g;
            }
        }
    }

    /// Coins repaid to the town's lenders by each place's borrowers.
    pub fn receive(&mut self, paid: &[f64]) {
        for (v, &p) in paid.iter().enumerate() {
            if p > 0.0 {
                self.cash[self.town[v] as usize] += p;
                self.claims[v] = (self.claims[v] - p).max(0.0);
                self.flows.repaid += p;
            }
        }
    }

    /// The town's lenders' share (by their claims against the families'
    /// `local` ones) of each place's `total` repaid or lost.
    pub fn their_part(&self, total: &[f64], local: &[f64]) -> Vec<f64> {
        let share = self.local_share(local);
        (0..total.len()).map(|v| total[v] * (1.0 - share[v])).collect()
    }

    /// Debts lost (written off, cancelled) from their claims.
    pub fn lose(&mut self, lost: &[f64]) {
        for (c, l) in self.claims.iter_mut().zip(lost) {
            self.flows.lost += l.min(*c).max(0.0);
            *c = (*c - l).max(0.0);
        }
    }

    /// The lenders live on their profits: each month they spend
    /// `spend_share` of what they own beyond their starting capital (their
    /// purse and their claims) in their town, as far as their purse goes,
    /// paying its families by their members. Returns coins each household
    /// earned, and the coins spent per town.
    pub fn spend(&mut self, location: &[u32], members: &[f64], config: &Config) -> (Vec<f64>, Vec<f64>) {
        let n = self.cash.len();
        let mut owned = self.cash.clone();
        for v in 0..n {
            if self.town[v] >= 0 {
                owned[self.town[v] as usize] += self.claims[v];
            }
        }
        let people = by_village(members, location, n);
        let spent: Vec<f64> = (0..n)
            .map(|t| {
                let beyond = (owned[t] - self.capital[t]).max(0.0);
                if people[t] > 0.0 {
                    (config.finance.spend_share * beyond).min(self.cash[t].max(0.0))
                } else {
                    0.0
                }
            })
            .collect();
        for (c, s) in self.cash.iter_mut().zip(&spent) {
            *c -= s;
        }
        self.flows.spent += spent.iter().sum::<f64>();
        let earned = (0..members.len())
            .map(|h| {
                let v = location[h] as usize;
                div_or(spent[v] * members[h], people[v], 0.0)
            })
            .collect();
        (earned, spent)
    }

    /// This month's borrowing `asked` and coins on `offer` in each place
    /// move the averages, and the averages set each place's yearly
    /// `interest` rate: `credit.interest` times (asked over offered, over
    /// `usual_share`) to the power `rate_response`, between `lowest_rate`
    /// and `highest_rate`.
    pub fn move_rates(&mut self, interest: &mut [f64], asked: &[f64], offer: &[f64], config: &Config) {
        let cfg = &config.finance;
        let keep = 1.0 - 1.0 / cfg.rate_months.max(1.0);
        for v in 0..interest.len() {
            self.asked[v] = keep * self.asked[v] + (1.0 - keep) * asked[v].max(0.0);
            self.offered[v] = keep * self.offered[v] + (1.0 - keep) * offer[v].max(0.0);
            let ratio = if self.asked[v] <= 0.0 {
                0.0
            } else if self.offered[v] <= 0.0 {
                f64::INFINITY
            } else {
                self.asked[v] / self.offered[v] / cfg.usual_share
            };
            let rate = config.credit.interest * ratio.powf(cfg.rate_response);
            interest[v] = rate.clamp(cfg.lowest_rate, cfg.highest_rate);
        }
    }

    /// Plots taken for debts in each place: theirs now, worth `value` of
    /// their claims there.
    pub fn take_land(&mut self, plots: &[f64], value: &[f64]) {
        for v in 0..plots.len() {
            if plots[v] > 0.0 {
                self.land[v] += plots[v];
                self.claims[v] = (self.claims[v] - value[v]).max(0.0);
                self.flows.land_taken += plots[v];
            }
        }
    }

    /// Their land's share of the harvest: into their barn, to be sold.
    pub fn into_barn(&mut self, grain: &[f64]) {
        for (b, g) in self.barn.iter_mut().zip(grain) {
            *b += g;
            self.flows.rent += g;
        }
    }

    /// Their grain is sold to the dealers of each place's market town at
    /// the town's price, as far as the dealers' coins go (beyond what they
    /// have `promised` to villages this month); the rest waits in the barn.
    /// Returns rations sold per place.
    pub fn sell_grain(
        &mut self,
        dealers_grain: &mut [f64],
        dealers_cash: &mut [f64],
        town_price: &[f64],
        promised: &[f64],
    ) -> Vec<f64> {
        let n = self.barn.len();
        let mut asked = vec![0.0; n];
        for v in 0..n {
            if self.town[v] >= 0 {
                let t = self.town[v] as usize;
                asked[t] += self.barn[v] * town_price[t];
            }
        }
        let afford: Vec<f64> =
            (0..n).map(|t| 1.0f64.min(div_or((dealers_cash[t] - promised[t]).max(0.0), asked[t], 1.0))).collect();
        let mut sold = vec![0.0; n];
        for v in 0..n {
            if self.town[v] < 0 || self.barn[v] <= 0.0 {
                continue;
            }
            let t = self.town[v] as usize;
            sold[v] = self.barn[v] * afford[t];
            let paid = sold[v] * town_price[t];
            self.barn[v] -= sold[v];
            dealers_grain[t] += sold[v];
            dealers_cash[t] -= paid;
            self.cash[t] += paid;
        }
        sold
    }

    /// Each month they offer `land_sale_share` of the land they hold in a
    /// place to its families with coins to `spare`, who put up to
    /// `credit.buyers_spend` of them into it, at the place's `plot_price`:
    /// the richest buyers first, each as far as its coins go. Returns
    /// plots sold per place.
    pub fn sell_land(
        &mut self,
        households: &mut Households,
        spare: &[f64],
        plot_price: &[f64],
        config: &Config,
    ) -> Vec<f64> {
        let n = self.land.len();
        let loc = households.location.clone();
        let offer: Vec<f64> = (0..n).map(|v| config.finance.land_sale_share * self.land[v]).collect();
        let can_buy: Vec<f64> = (0..households.len())
            .map(|h| {
                let v = loc[h] as usize;
                if offer[v] > 0.0 {
                    div_or(config.credit.buyers_spend * spare[h].max(0.0), plot_price[v], 0.0)
                } else {
                    0.0
                }
            })
            .collect();
        let wanted = by_village(&can_buy, &loc, n);
        let sold: Vec<f64> = (0..n).map(|v| offer[v].min(wanted[v])).collect();
        let bought = crate::credit::biggest_first(&can_buy, &sold, &loc);
        for h in 0..households.len() {
            if bought[h] > 0.0 {
                let v = loc[h] as usize;
                households.land[h] += bought[h];
                households.money[h] -= bought[h] * plot_price[v];
            }
        }
        for v in 0..n {
            if sold[v] > 0.0 {
                self.land[v] -= sold[v];
                self.cash[self.town[v] as usize] += sold[v] * plot_price[v];
                self.flows.land_sold += sold[v];
            }
        }
        sold
    }
}

/// How much more of their spare coins families lend at each place's
/// interest rate than at the usual one: (rate over usual) to the power
/// `supply_response`.
pub fn willing(interest: &[f64], config: &Config) -> Vec<f64> {
    interest.iter().map(|r| div_or(*r, config.credit.interest, 1.0).powf(config.finance.supply_response)).collect()
}
