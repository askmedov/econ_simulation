//! What life in a place offers, for whoever weighs what to do there.
//!
//! How satisfied people are can't tell whether a place is well run: they take
//! for granted what they have long had, and what everybody has. So this asks the
//! question people decide by, how satisfied would I be over the years I look
//! ahead to, and leaves both out. What each of them holds dear stays in: the
//! thrifty are asked about being secure more than the ambitious.

use crate::conditions::Conditions;
use crate::decide::{on_offer, weigh, Weighed};
use crate::lanes::{self, Lanes};
use crate::life::{homes_of, ration, HomeRow, Moment};
use crate::person::{Words, TRADES};
use crate::place::{Home, Place, Usual};
use std::ops::Range;

/// The people of a place as they are now, to be asked how life would be for
/// them under one set of conditions or another.
///
/// It sees what pay, prices, the levy, illness, danger and rest do, and lasting
/// payments as they are now. It doesn't see what a healer, a school, homes to be
/// had, food relief or comfort in grief are worth to those who would use them.
pub struct Prospects<'a> {
    place: &'a Place,
    /// What each home earns and needs, now that people have been born, have
    /// died and have married since it was last reckoned.
    homes: Vec<Home>,
    moment: Moment<'a>,
    eight: bool,
}

impl<'a> Prospects<'a> {
    pub(crate) fn of(place: &'a Place, moment: Moment<'a>, eight: bool) -> Prospects<'a> {
        let mut homes = place.homes.clone();
        homes.iter_mut().for_each(|home| (home.earned, home.need) = (0, 0));
        for p in &place.people {
            let home = &mut homes[p.home as usize];
            home.earned += p.earned as u32;
            home.need += (ration(p.age(moment.quarter).max(0) as f32, moment.settings) * 1000.0).round() as u32;
        }
        Prospects { place, homes, moment, eight }
    }

    /// What life would offer each of `who` (by their numbers among
    /// `Place::people`) if the place were like this from now on, from 0 to 1. A
    /// child is pictured grown.
    pub fn under(&self, conditions: &Conditions, who: Range<usize>) -> Vec<f32> {
        let mut offered = Vec::with_capacity(who.len());
        #[cfg(target_arch = "x86_64")]
        if self.eight {
            assert!(lanes::can_take_eight());
            // Sound: the processor has just been asked.
            unsafe { self.by_eights(conditions, who, &mut offered) };
            return offered;
        }
        self.go_over::<f32>(conditions, who, &mut offered);
        offered
    }

    /// (Compiled for AVX2 with all it calls, which is what `Eight` asks for.)
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn by_eights(&self, conditions: &Conditions, who: Range<usize>, offered: &mut Vec<f32>) {
        self.go_over::<lanes::Eight>(conditions, who, offered);
    }

    #[inline(always)]
    fn go_over<L: Lanes>(&self, conditions: &Conditions, who: Range<usize>, offered: &mut Vec<f32>) {
        let (place, s) = (self.place, self.moment.settings);
        // (What those who live with them would earn goes up and down with pay,
        // as it does on average here.)
        let paid = |pay: &[f32; TRADES]| pay.iter().zip(place.workers).map(|(pay, n)| pay * n as f32).sum::<f32>();
        let pay = conditions.take_home();
        let (now, then) = (paid(&place.pay), paid(&pay));
        let others = if now > 0.0 { then / now } else { 1.0 };
        let weighed = Weighed::staying(&pay, conditions, s);
        let (a_head, goods) = s.ordinary;
        let usual =
            Usual { security: 0.5, family: 0.5, standing: 0.5, rest: s.half_rested, a_head, goods, ..Usual::default() };
        let rows: Vec<HomeRow> = match who.len() * 2 < self.homes.len() {
            // (a council asks for a few people only)
            true => Vec::new(),
            false => self.homes.iter().map(|home| weigh(home, conditions)).collect(),
        };
        for people in place.people[who].chunks(L::N) {
            let home = if rows.is_empty() {
                let own: [HomeRow; lanes::MOST] = std::array::from_fn(|k| {
                    people.get(k).map_or([1.0; 8], |p| weigh(&self.homes[p.home as usize], conditions))
                });
                L::turn_round_shares(std::array::from_fn(|k| &own[k]))
            } else {
                homes_of::<L>(people, &rows)
            };
            let offer = on_offer(&Words::<L>::of(people), &home, &weighed, others, &usual, &self.moment);
            let mut of = [0; lanes::MOST];
            L::store_whole((offer.within(0.0, 1.0) * L::all(FINELY)).to_whole(), &mut of);
            offered.extend(of[..people.len()].iter().map(|&x| x as f32 * (1.0 / FINELY)));
        }
    }
}

/// In how many steps what is offered is told.
const FINELY: f32 = (1 << 22) as f32;
