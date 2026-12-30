//! What each person decides: to see a healer, to save more or less, to change
//! trade.
//!
//! One question answers every choice: how satisfied would I be over the
//! years I look ahead to, if I did this? So one rule, `foresee`, scores every
//! option, with only what the option changes put in.
//!
//! Deciding only reads the place and writes nothing but the person's own
//! mind; who gets what they ask for is for `settle`. So the order people are
//! taken in can't matter.

use crate::conditions::Conditions;
use crate::lanes::Lanes;
use crate::life::{able, here, homes_of, note, HomeRow, Moment, Notes};
use crate::luck::Ask;
use crate::person::{Words, TEACHING, TRADES};
use crate::place::{Home, Place, Usual};
use crate::satisfaction::{by_trade, cost_of_living, esteem, frailty, learning, security, standing, Measure};
use crate::settings::Settings;

/// What several people know of their lives, whatever they decide.
struct Own<'a, L> {
    s: &'a Settings,
    usual: &'a Usual,
    measure: Measure<L>,
    /// Quarters they look ahead, and 1 over that.
    ahead: L,
    one_ahead: L,
    /// Farthings a quarter's living costs their home, and 1 over that.
    living: L,
    one_living: L,
    one_member: L,
    /// Pieces of goods owned a head.
    goods: L,
    one_price: L,
    /// The share of their goods that will have worn out and been replaced.
    renewed: L,
    /// The part of standing that comes from schooling.
    learning: L,
    family: L,
    /// Health of a sound person their age (and 1 over it), and the table's
    /// chance of dying in a quarter.
    sound: L,
    one_sound: L,
    death: L,
    /// Farthings the others at home earn.
    others: L,
}

/// What an option changes.
#[derive(Clone, Copy)]
struct Life<L> {
    /// Health missing.
    gap: L,
    /// Farthings they would earn a quarter in full health, on average over
    /// the time they look ahead, and how their trade is looked up to.
    wage: L,
    trade: L,
    /// Farthings the home holds, and quarters' living it would keep.
    held: L,
    keeps: L,
}

impl<L: Lanes> Own<'_, L> {
    /// How satisfied they expect to be, on average, over the time ahead.
    #[inline(always)]
    fn foresee(&self, life: Life<L>) -> L {
        let (all, s) = (L::all, self.s);
        let (zero, one) = (all(0.0), all(1.0));
        // Ill health mends by the same share each quarter: together that is
        // 1/share quarters of it, spread over the time ahead.
        let health = self.sound - life.gap * (all(1.0 / s.mending) * self.one_ahead).min(one);
        let survives = one - self.death * frailty(life.gap * self.one_sound, s);

        // They save until they hold what they would keep, and spend the rest
        // on goods.
        let income = self.others + life.wage * able(health, s);
        let provided = ((income + life.held * self.one_ahead) * self.one_living).within(0.0, 1.0);
        let in_the_end = life.held + self.ahead * (income - self.living);
        let held = in_the_end.min(life.keeps * self.living).max(zero);
        let spent = ((in_the_end - held) * self.one_ahead).max(zero);
        let bought = spent * self.one_price * self.one_member * all(s.goods_wear_one_in as f32);
        let goods = self.goods + self.renewed * (bought - self.goods);

        let secure = security(held * self.one_living, s);
        let stands = standing(held * self.one_member, goods, life.trade, self.learning, self.usual, s);
        provided * health * survives.max(zero) * self.measure.rest(secure, self.family, stands, self.usual)
    }
}

/// The average skill, over the `ahead` quarters to come, of those with
/// `practice` quarters in their trade.
#[inline(always)]
fn skill_ahead<L: Lanes>(practice: L, ahead: L, one_ahead: L, s: &Settings) -> L {
    // What is still to be learned goes in a straight line to nothing.
    let left = (L::all(s.learning_quarters) - practice).max(L::all(0.0));
    let half = L::all(0.5);
    let missing = L::choose(left.below(ahead), half * left * left * one_ahead, left - half * ahead);
    L::all(1.0) - L::all((1.0 - s.beginner) / s.learning_quarters) * missing
}

/// What people weigh of a home: what it earns, what a quarter's living costs
/// it, 1 over its members and over its grown people, what it holds (coins and
/// the worth of its food) and the coins alone, the goods it owns a head and
/// the quarters' living it keeps.
fn weigh(home: &Home, conditions: &Conditions) -> HomeRow {
    let one_member = 1.0 / home.members.max(1) as f32;
    [
        home.earned as f32,
        cost_of_living(home.need, conditions) as f32,
        one_member,
        1.0 / home.grown.max(1) as f32,
        home.coins as f32 + home.food as f32 * (conditions.food_price as f32 * 0.001),
        home.coins as f32,
        home.goods as f32 * 0.01 * one_member,
        home.keeps,
    ]
}

#[inline(always)]
pub(crate) fn decide<L: Lanes>(place: &mut Place, conditions: &Conditions, moment: &Moment, notes: &mut Notes) {
    let (s, tables, quarter) = (moment.settings, moment.tables, moment.quarter);
    let all = L::all;
    let (zero, half, one) = (all(0.0), all(0.5), all(1.0));
    let told_pay = by_trade(&place.told_pay);
    let esteem = esteem(&place.told_pay);
    let fee = conditions.healer_fee as f32;
    let one_price = 1.0 / conditions.goods_price.max(1) as f32;
    // A store of food counts for its price.
    let food_share =
        conditions.food_price as f32 / (conditions.food_price + conditions.firewood_price).max(1) as f32 * s.food_kept;
    notes.asking_healer.clear();
    notes.asking_trade.clear();
    notes.homes.clear();
    notes.homes.extend(place.homes.iter().map(|home| weigh(home, conditions)));

    for (batch, people) in place.people.chunks_mut(L::N).enumerate() {
        let mut words = Words::<L>::of(people);
        let home = homes_of::<L>(people, &notes.homes);
        let [earned, living, one_member, one_grown, held, coins, goods, home_keeps] = home;
        let ids = words.id();
        let trades = words.trade();
        let age = words.age(quarter);
        let years = words.years(quarter);
        let child = L::from_whole(age).below(all((s.grown * 4) as f32));
        let grown = L::not(child);
        let practice = words.practice(quarter);
        let threshold = L::look_up(&tables.threshold, words.decisiveness());
        let ahead = all(s.look_ahead.0) + all(s.look_ahead.1 - s.look_ahead.0) * words.patience();
        let one_ahead = one / ahead;
        let sound = L::look_up(&tables.sound_health, years);
        let own = Own {
            s,
            usual: &place.usual,
            measure: Measure::of(&words, s),
            ahead,
            one_ahead,
            living,
            one_living: one / living,
            one_member,
            goods,
            one_price: all(one_price),
            renewed: ahead / (ahead + all(s.goods_wear_one_in as f32)),
            learning: learning(words.schooling(), s),
            family: words.family(),
            sound,
            one_sound: one / sound,
            death: L::look_up(&tables.death, years),
            others: (earned - words.earned()).max(zero),
        };
        let wage = L::look_up(&told_pay, trades) * skill_ahead(practice, ahead, one_ahead, s);
        let as_it_is = Life {
            gap: (sound - words.health()).max(zero),
            wage: L::choose(grown, wage, zero),
            trade: L::look_up(&esteem, trades),
            held,
            keeps: home_keeps + all(food_share),
        };
        let carry_on = own.foresee(as_it_is);

        // A healer. (For a child it is weighed in the same way on its behalf:
        // its traits are near its parents'.)
        let mut asks_healer = zero.below(zero);
        if conditions.healer_room > 0 {
            let seen =
                Life { gap: as_it_is.gap * all(1.0 - s.healer_mends), held: as_it_is.held - all(fee), ..as_it_is };
            let gain = own.foresee(seen) - carry_on;
            let can_pay = L::not(coins.below(all(fee)));
            asks_healer = L::both(can_pay, (threshold * all(s.step_healer)).below(gain));
        }

        // Saving more or less. A purse follows all the grown people of the
        // home, so each can move it only so far.
        let moves = all(s.keeps_step) * one_grown;
        let more = own.foresee(Life { keeps: as_it_is.keeps + moves, ..as_it_is }) - carry_on;
        let less = own.foresee(Life { keeps: as_it_is.keeps - moves, ..as_it_is }) - carry_on;
        let step = L::choose(less.below(more), all(s.keeps_step), all(-s.keeps_step));
        let worth_it = L::both(grown, (threshold * all(s.step_saving)).below(more.max(less)));
        let was = words.keeps();
        let keeps = L::choose(worth_it, (was + step).within(0.0, s.keeps_most), was);

        // Another trade: the best of those with an opening, as it looks today.
        let ready = L::both(grown, L::not(practice.below(all(s.pause as f32))));
        let nothing = all(-1.0);
        let (mut best, mut best_trade) = (nothing, zero);
        let new_skill = skill_ahead(zero, ahead, one_ahead, s);
        let unknown = all(s.unknown) * words.caution();
        for t in 0..TRADES {
            if conditions.openings[t] == 0 {
                continue;
            }
            let there = Life { wage: all(told_pay[t]) * new_skill, trade: all(esteem[t]), ..as_it_is };
            let looks = (moment.luck.draws::<L>(ids, Ask::Look, t as u32) - half) * all(2.0 * s.chance);
            let gain = own.foresee(there) - carry_on - unknown + looks;
            let mut can = L::both(ready, L::not(L::same(trades, L::whole(t as u32))));
            if t == TEACHING {
                can = L::both(can, L::same(words.reads(), L::whole(1)));
            }
            let better = L::both(can, best.below(gain));
            best = L::choose(better, gain, best);
            best_trade = L::choose(better, all((t + 1) as f32), best_trade);
        }

        // The urge to make the change on their mind builds up while they see
        // a gain in it, and fades by itself.
        let old_mind = words.mind();
        let found = nothing.below(best);
        let another = L::both(found, half.below((best_trade - old_mind).size()));
        let left = words.urge() * all(s.urge_left);
        let left = L::choose(another, left * all(s.urge_carried), left);
        let new_urge = L::choose(found, (left + best).within(0.0, 7.9), left);
        let acts = L::both(L::both(found, zero.below(best)), threshold.below(new_urge));
        words.set_urge(new_urge);
        words.set_mind_and_keeps(L::choose(found, best_trade, old_mind), keeps);
        words.put_back(people);

        let here = here(people);
        let first = (batch * L::N) as u32;
        note(L::bits(asks_healer) & here, first, &mut notes.asking_healer);
        note(L::bits(acts) & here, first, &mut notes.asking_trade);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::skill;

    #[test]
    fn beginners_expect_to_learn_and_look_further_ahead_expect_more() {
        let s = Settings::default();
        // Against adding up quarter by quarter, halfway through each.
        for practice in [0.0, 2.0, 6.0, 30.0] {
            for ahead in [2.0f32, 5.0, 6.0, 9.0, 16.0] {
                let steps = (ahead * 100.0) as i32;
                let sum: f32 = (0..steps).map(|i| skill::<f32>(practice + (i as f32 + 0.5) / 100.0, &s)).sum();
                let by_rule = skill_ahead::<f32>(practice, ahead, 1.0 / ahead, &s);
                assert!((sum / steps as f32 - by_rule).abs() < 1e-3, "{practice} {ahead}");
            }
        }
    }
}
