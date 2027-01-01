//! How satisfying a life is.
//!
//! Used twice: for the life a person has, and in deciding for the lives they
//! could have. Both must be judged by the same rules, or people would choose
//! what doesn't satisfy them.

use crate::conditions::Conditions;
use crate::lanes::Lanes;
use crate::person::{Words, TRADES};
use crate::place::Usual;
use crate::settings::Settings;

/// Numbers by trade, padded so that any number a trade can be is in the
/// table.
pub(crate) type ByTrade = [f32; 8];

pub(crate) fn by_trade(of: &[f32; TRADES]) -> ByTrade {
    std::array::from_fn(|t| of.get(t).copied().unwrap_or(0.0))
}

/// How each trade is looked up to, 0 to 1, for what it pays against the others
/// that are there.
pub(crate) fn esteem(pay: &[f32; TRADES]) -> ByTrade {
    let there = pay.iter().filter(|&&pay| pay > 0.0).count().max(1);
    let usual = (pay.iter().sum::<f32>() / there as f32).max(1.0);
    by_trade(&pay.map(|p| p / (p + usual)))
}

/// From how many quarters they could live on what they hold.
#[inline(always)]
pub(crate) fn security<L: Lanes>(quarters: L, s: &Settings) -> L {
    quarters / (quarters + L::all(s.half_secure))
}

/// How much somebody of this `age` (in quarters) misses a family of their own,
/// from 0 to 1. The young have the home they were born to, so it comes with the
/// years.
#[inline(always)]
pub(crate) fn wants_family<L: Lanes>(age: L, s: &Settings) -> L {
    let (from, to) = s.alone_from;
    ((age - L::all(from * 4.0)) * L::all(0.25 / (to - from))).within(0.0, 1.0)
}

/// The family part for somebody single.
#[inline(always)]
pub(crate) fn single<L: Lanes>(age: L, s: &Settings) -> L {
    L::all(s.married) - L::all(s.married - s.alone) * wants_family(age, s)
}

/// What `children` add to the family part.
#[inline(always)]
pub(crate) fn children_add<L: Lanes>(children: L, s: &Settings) -> L {
    L::all(s.children_add) * children / (children + L::all(2.0))
}

/// From wealth a head (what they hold and the goods they own) against the
/// neighbours', how their trade is looked up to, and schooling (`schooled`).
#[inline(always)]
pub(crate) fn standing<L: Lanes>(a_head: L, goods: L, trade: L, schooled: L, usual: &Usual, s: &Settings) -> L {
    let all = L::all;
    let w = &s.standing;
    all(w.held) * a_head / (a_head + all(usual.a_head.max(1.0)))
        + all(w.goods) * goods / (goods + all(usual.goods.max(0.1)))
        + all(w.trade) * trade
        + all(w.schooling) * schooled
}

/// How much of what schooling can give those have who were taught for so many
/// years, from 0 to 1.
#[inline(always)]
pub(crate) fn schooled<L: Lanes>(years: L, s: &Settings) -> L {
    years / (years + L::all(s.half_schooled))
}

/// From the share of their days they rest (times what a day of it gives).
#[inline(always)]
pub(crate) fn rested<L: Lanes>(rests: L, s: &Settings) -> L {
    rests / (rests + L::all(s.half_rested))
}

/// What a quarter adds to people's grievance against those who govern them, for
/// each whole of their pay that is taken: those feel it most who have little
/// put by, are hungry, or are worse off than they are used to.
#[inline(always)]
pub(crate) fn grieves<L: Lanes>(fed: L, [security, _, standing, _]: [L; 4], used: [L; 4], s: &Settings) -> L {
    let (all, zero) = (L::all, L::all(0.0));
    let fallen = (used[0] - security).max(zero) + (used[2] - standing).max(zero);
    let harder = all(s.grieves_poor) * (all(1.0) - security)
        + all(s.grieves_hungry) * (all(1.0) - fed)
        + all(s.grieves_fallen) * fallen;
    all(s.grieves) * (all(1.0) + harder)
}

/// How a part feels: a half if it is as usual, more or less by how far it is
/// from what the person is used to and from what is usual around them.
#[inline(always)]
pub(crate) fn judged<L: Lanes>(x: L, used: L, usual: f32) -> L {
    (L::all(0.5) + x - L::all(0.5) * (used + L::all(usual))).within(0.0, 1.0)
}

/// What several people measure security, family, standing and rest by.
#[derive(Clone, Copy)]
pub(crate) struct Measure<L> {
    pub used: [L; 4],
    weights: [L; 4],
    /// 1 over all the weights together.
    share: L,
    half_rested: f32,
}

impl<L: Lanes> Measure<L> {
    #[inline(always)]
    pub fn of(people: &Words<L>, s: &Settings) -> Measure<L> {
        let mut weights = s.weights.map(L::all);
        weights[0] = weights[0] + people.thrift();
        weights[2] = weights[2] + people.ambition();
        let all = weights[0] + weights[1] + weights[2] + weights[3];
        Measure { used: people.used(), weights, share: L::all(1.0) / all, half_rested: s.half_rested }
    }

    /// Security, family, standing and rest together, each judged half against what
    /// the person is used to, half against the neighbours.
    #[inline(always)]
    pub fn together(&self, [security, family, standing, rest]: [L; 4], usual: &Usual) -> L {
        let rests = usual.rest * usual.rest_gives;
        (self.weights[0] * judged(security, self.used[0], usual.security)
            + self.weights[1] * judged(family, self.used[1], usual.family)
            + self.weights[2] * judged(standing, self.used[2], usual.standing)
            + self.weights[3] * judged(rest, self.used[3], rests / (rests + self.half_rested)))
            * self.share
    }
}

/// What they are used to afterwards.
#[inline(always)]
pub(crate) fn gets_used<L: Lanes>(used: L, x: L, s: &Settings) -> L {
    let change = x - used;
    used + change * L::choose(change.below(L::all(0.0)), L::all(s.used_down), L::all(s.used_up))
}

/// How well people are, on average, where so much illness is about, against
/// where there is the usual.
pub(crate) fn well(illness: f32, s: &Settings) -> f32 {
    // Each quarter an illness takes a share of their health now and then, and
    // some of what is missing mends: where the two are even.
    let health = |illness: f32| {
        (0..4).fold(1.0f32, |health, _| {
            let ill = (s.illness * illness * (2.0 - health)).min(1.0);
            let kept = 1.0 - s.illness_takes * ill;
            s.mending * kept / (1.0 - (1.0 - s.mending) * kept)
        })
    };
    health(illness) / health(1.0)
}

/// How many times likelier than the table says death is, for those whose
/// health is `below` (a share) a sound person's.
#[inline(always)]
pub(crate) fn frailty<L: Lanes>(below: L, s: &Settings) -> L {
    L::all(s.frailty_base) + below * (L::all(s.frailty_slope) + L::all(s.frailty_steep) * below)
}

/// Farthings a quarter's food and firewood cost those who need `need`
/// thousandths of what a grown person does.
pub(crate) fn cost_of_living(need: u32, conditions: &Conditions) -> i64 {
    (need as i64 * (conditions.food_price + conditions.firewood_price) as i64 / 1000).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gain_pleases_for_about_a_year_and_a_loss_hurts_for_about_three() {
        let s = Settings::default();
        let neighbours = 0.5;
        // How long until most (62%) of getting used to it is done.
        let until_used = |to: f32| {
            let (mut used, mut quarters) = (0.5, 0);
            while ((used - 0.5) / (to - 0.5)) < 0.62 {
                used = gets_used::<f32>(used, to, &s);
                quarters += 1;
            }
            quarters
        };
        assert_eq!((until_used(0.8), until_used(0.2)), (4, 12));
        // At first all of the change is felt; once they are used to it, only
        // what sets them apart from the neighbours.
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-5, "{a} {b}");
        near(judged::<f32>(0.5, 0.5, neighbours), 0.5);
        near(judged::<f32>(0.8, 0.5, neighbours), 0.8);
        near(judged::<f32>(0.8, 0.8, neighbours), 0.65);
        near(judged::<f32>(0.8, 0.8, 0.8), 0.5);
    }

    #[test]
    fn goods_raise_standing_and_so_does_what_is_held() {
        let s = Settings::default();
        let usual = Usual { a_head: 200.0, goods: 10.0, ..Usual::default() };
        let of = |a_head, goods| standing::<f32>(a_head, goods, 0.5, 0.0, &usual, &s);
        assert!(of(200.0, 20.0) > of(200.0, 10.0) + 0.02);
        assert!(of(400.0, 10.0) > of(200.0, 10.0) + 0.02);
    }

    #[test]
    fn where_twice_as_many_fall_ill_people_are_a_little_less_well() {
        let s = Settings::default();
        // Against living through it, quarter by quarter.
        let lived = |illness: f64| {
            let (mut health, mut sum) = (1.0f64, 0.0);
            let (luck, n) = (crate::luck::Luck::new(1, 0), 400_000);
            for quarter in 0..n {
                let ill = s.illness as f64 * illness * (2.0 - health);
                health += s.mending as f64 * (1.0 - health);
                if (luck.draw(quarter, crate::luck::Ask::Ill, 0) as f64) < ill {
                    health *= 1.0 - s.illness_takes as f64;
                }
                sum += health;
            }
            sum / n as f64
        };
        assert_eq!(well(1.0, &s), 1.0);
        for illness in [0.0, 0.5, 2.0, 5.0] {
            let expected = lived(illness) / lived(1.0);
            assert!((well(illness as f32, &s) as f64 - expected).abs() < 0.01, "{illness} {expected}");
        }
    }
}
