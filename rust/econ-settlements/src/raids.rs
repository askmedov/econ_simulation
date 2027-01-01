//! Robbers: how they band together, whom they rob, and who drives them off.
//!
//! They don't just happen. Whoever robs is one of the people, from a place that
//! has given them enough of it, and what they take comes from homes and goes to
//! homes.

use crate::chronicle::What;
use crate::order::{Crime, For};
use crate::reach::{Map, NOWHERE};
use crate::settings::Policing;
use crate::settlement::Settlement;
use crate::settlements::Settlements;
use econ_agents::luck::{Ask, Luck};
use econ_agents::{Country, Payment, Place};

/// What a draw is for. (The council's are numbered below these.)
#[derive(Clone, Copy)]
pub(crate) enum Draw {
    CaughtAtHome = 64,
    CaughtStealing,
    Sentence,
    FromWhom,
    /// For a band, by the number of the first in it.
    Strikes,
    DrivenOff,
    /// How a place looks to them.
    Looks = 128,
    /// Which homes they take from: two draws for each.
    Homes = 4096,
}

pub(crate) fn draw(luck: &Luck, id: u32, what: Draw) -> f32 {
    draws(luck, id, what, 0)
}

fn draws(luck: &Luck, id: u32, what: Draw, which: u32) -> f32 {
    luck.draw(id, Ask::Founding, what as u32 + which)
}

/// What is said of robbery around a market: what it brings in a quarter, and
/// the chance of being caught at it away from home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Said {
    pub brings: f32,
    pub caught: f32,
}

impl Said {
    /// What people think who have never heard of any.
    pub fn unheard_of(s: &Policing) -> Said {
        Said { brings: s.hoped_for, caught: s.hoped_caught }
    }

    fn hear(&mut self, now: Said, how_much: f32) {
        self.brings += (now.brings - self.brings) * how_much;
        self.caught += (now.caught - self.caught) * how_much;
    }
}

/// A robber: the market they trade at, their place and number.
type Robber = (u32, u32, u32);

impl Settlements {
    /// Where people of this place meet others: at its market, or at home.
    pub(crate) fn meets_at(&self, place: usize) -> usize {
        match self.areas.market[place] {
            NOWHERE => place,
            market => market as usize,
        }
    }

    /// A quarter's robbery. What was taken in the last one is shared out; then
    /// those who trade at the same market band together, and strike where it is
    /// most worth it.
    pub(crate) fn rob(&mut self, country: &Country, luck: &Luck) {
        let s = self.settings.policing.clone();
        self.share_loot();
        let mut robbers: Vec<Robber> = Vec::new();
        for (number, x) in self.list.iter().enumerate() {
            let market = self.meets_at(number) as u32;
            robbers.extend(x.order.robbers.iter().map(|&id| (market, number as u32, id)));
        }
        robbers.sort_unstable();
        let unheard_of = Said::unheard_of(&s);
        self.said.iter_mut().for_each(|said| said.hear(unheard_of, s.forgets));
        for of_a_market in robbers.chunk_by(|a, b| a.0 == b.0) {
            let (mut took, mut caught) = (0, 0);
            let bands = of_a_market.len().div_ceil(s.band_most);
            for k in 0..bands {
                let band: Vec<Robber> = of_a_market.iter().skip(k).step_by(bands).copied().collect();
                if draw(luck, band[0].2, Draw::Strikes) < s.strikes {
                    let went = self.raid(country, &band, luck, &s);
                    (took, caught) = (took + went.0, caught + went.1);
                }
            }
            let each = |sum: f32| sum / of_a_market.len() as f32;
            let now = Said { brings: each(took as f32), caught: each(caught as f32) };
            self.said[of_a_market[0].0 as usize].hear(now, 0.25);
        }
    }

    /// Gives those who took something what they got. (What nobody is there to
    /// take stays hidden.)
    fn share_loot(&mut self) {
        let mut taken: Vec<(u32, u32, i64)> = Vec::new();
        self.list.iter_mut().for_each(|x| taken.append(&mut x.order.takings));
        for (place, person, coins) in taken {
            self.list[place as usize].order.due.push((Payment { person, coins, lasting: false }, For::Loot));
        }
    }

    /// A band strikes where much is to be had and few guard it, not too far
    /// away, and where none of them lives. Gives back the farthings they take
    /// and how many of them are caught.
    fn raid(&mut self, country: &Country, band: &[Robber], luck: &Luck, s: &Policing) -> (i64, usize) {
        let (n, first) = (band.len() as f32, band[0].2);
        let at = band[0].0 as usize;
        let mut best = (0.0, None);
        for (k, (place, far)) in self.map.around(at, s.reach).enumerate() {
            let x = &self.list[place];
            if x.lived_in < 2 || band.iter().any(|robber| robber.1 as usize == place) {
                continue;
            }
            let homes = (x.lived_in as f32 / (n * s.homes_each)).min(1.0);
            let rich = x.purse.paid / x.lived_in as f32 * homes;
            // (what was taken lately can't be taken again)
            let left = 1.0 / (1.0 + 20.0 * x.order.lost);
            let looks = 0.6 + 0.8 * draws(luck, first, Draw::Looks, k as u32);
            let worth = rich * left * (1.0 - x.drives_off(n, s)) * looks / (1.0 + 0.1 * far);
            if worth > best.0 {
                best = (worth, Some(place));
            }
        }
        let Some(target) = best.1 else { return (0, 0) };

        let quarter = country.quarter;
        let (x, place) = (&mut self.list[target], &country.places[target]);
        let (off, hard) = (draw(luck, first, Draw::DrivenOff) < x.drives_off(n, s), x.order.hard);
        x.order.tally.raids += 1;
        x.order.tally.driven_off += off as u32;
        let took = if off { 0 } else { x.is_robbed(place, band, luck, s) };
        let chance = if off { s.caught_if_driven_off } else { s.caught_anyway };
        let mut caught = 0;
        for &(_, home, id) in band {
            if draw(luck, id, Draw::CaughtStealing) < chance {
                let home = &mut self.list[home as usize];
                // (punished as they do it where they were caught)
                home.punish(id, Crime::Robbery, hard, draw(luck, id, Draw::Sentence));
                home.order.robbers.retain(|&robber| robber != id);
                caught += 1;
            }
        }
        let robbers = band.len().min(255) as u8;
        let what = if off { What::DroveOff { robbers, caught: caught as u8 } } else { What::Raided { robbers } };
        self.list[target].tell(quarter, what);
        (took, caught)
    }
}

impl Settlement {
    /// The chance that its guards drive off so many robbers.
    pub fn drives_off(&self, robbers: f32, s: &Policing) -> f32 {
        let guards = self.council.guards as f32;
        s.guards_help * guards / (guards + robbers)
    }

    /// Each of a band takes from some homes here, rather from those who have
    /// much. Some people are killed.
    fn is_robbed(&mut self, place: &Place, band: &[Robber], luck: &Luck, s: &Policing) -> i64 {
        let n = place.people.len() as f32;
        let homes = (band.len() as f32 * s.homes_each).min(0.5 * self.lived_in as f32) as usize;
        let mut robbed: Vec<u16> = Vec::with_capacity(homes);
        let mut all = 0;
        for k in 0..homes {
            let (_, home, by) = band[k % band.len()];
            let one = |which: u32| {
                let who = (draws(luck, band[0].2, Draw::Homes, 2 * k as u32 + which) * n) as usize;
                let p = &place.people[who.min(place.people.len() - 1)];
                (place.homes[p.home as usize].coins, p.home, p.id)
            };
            let (coins, from, person) = one(0).max(one(1));
            let coins = (coins as f32 * s.takes) as i64;
            if !robbed.contains(&from) && self.order.take(person, coins, For::Taken { place: home, by }) {
                robbed.push(from);
                all += coins;
            }
        }
        self.order.raided = (self.order.raided + band.len() as f32 * s.each_kills / n).min(0.05);
        all
    }
}

impl Map {
    /// The places no further than `reach` from one, and how far they are.
    pub(crate) fn around(&self, from: usize, reach: f32) -> impl Iterator<Item = (usize, f32)> + '_ {
        let (across, places) = (self.across(), self.places());
        let (x, y, r) = (from % across, from / across, reach as usize);
        let rows = y.saturating_sub(r)..=(y + r).min(places.div_ceil(across).saturating_sub(1));
        let row = move |y: usize| {
            let (first, last) = (y * across + x.saturating_sub(r), y * across + (x + r).min(across - 1));
            first..(last + 1).min(places)
        };
        rows.flat_map(row).map(move |to| (to, self.distance(from, to))).filter(move |x| x.1 <= reach)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn around_a_place_is_all_that_is_near_and_nothing_else() {
        for places in [1, 7, 90, 100] {
            let map = Map::new(places);
            for from in 0..places {
                for reach in [0.0, 1.0, 3.5, 30.0] {
                    let near: Vec<usize> = (0..places).filter(|&to| map.distance(from, to) <= reach).collect();
                    assert!(map.around(from, reach).map(|x| x.0).eq(near), "{reach} around {from} of {places}");
                }
            }
        }
    }

    #[test]
    fn the_more_guards_the_likelier_a_band_is_driven_off_and_the_larger_it_is_the_less() {
        let s = Policing::default();
        let drives_off = |guards: u32, robbers: f32| {
            let mut x = Settlement::default();
            x.council.guards = guards;
            x.drives_off(robbers, &s)
        };
        assert_eq!(drives_off(0, 5.0), 0.0);
        assert!(drives_off(5, 5.0) < drives_off(20, 5.0) && drives_off(20, 5.0) < 1.0);
        assert!(drives_off(20, 5.0) > drives_off(20, 12.0));
    }
}
