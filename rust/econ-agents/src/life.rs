//! A quarter of life in one place.
//!
//! Its people work, each home buys and eats, and then each person's health,
//! luck and satisfaction are worked out. Who is born and who dies is only
//! noted here; `kin` carries it out once everybody has been seen, so that the
//! order they are taken in can't matter.

use crate::conditions::{Answer, Conditions};
use crate::kin;
use crate::lanes::{self, Lanes, Shares, Wholes, MOST};
use crate::luck::{Ask, Luck};
use crate::person::{Person, COARSE, FINE, NOBODY, TRADES};
use crate::place::{Home, Place, Usual};
use crate::settings::{Settings, Tables};
use crate::totals::Totals;

/// What is the same for everybody in a quarter.
pub(crate) struct Moment<'a> {
    pub settings: &'a Settings,
    pub tables: &'a Tables,
    pub luck: Luck,
    pub quarter: i32,
}

/// Lists filled anew for each place, kept to save asking for memory.
#[derive(Default)]
pub(crate) struct Notes {
    /// Who dies and who gives birth, by their number in the place, in order.
    pub dying: Vec<u32>,
    pub mothers: Vec<u32>,
    pub kin: kin::Lists,
}

/// Lives the quarter in `place`, eight people at a time if `eight`.
pub(crate) fn live_a_quarter(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    eight: bool,
    notes: &mut Notes,
    totals: &mut Totals,
) -> Answer {
    let mut answer = Answer::default();
    #[cfg(target_arch = "x86_64")]
    if eight {
        assert!(lanes::can_take_eight());
        // Sound: the processor has just been asked.
        unsafe { see_everybody_by_eights(place, conditions, moment, notes, &mut answer, totals) };
    } else {
        see_everybody::<f32>(place, conditions, moment, notes, &mut answer, totals);
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (eight, lanes::can_take_eight());
        see_everybody::<f32>(place, conditions, moment, notes, &mut answer, totals);
    }
    kin::births(place, moment, notes, &mut answer);
    kin::deaths(place, moment, notes, &mut answer, totals);
    totals.count(&answer);
    totals.people += place.people.len() as u64;
    for home in &place.homes {
        totals.coins_held += home.coins;
        totals.food_held += home.food as u64;
    }
    answer
}

/// (Compiled for AVX2 with all it calls, which is what `Eight` asks for.)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn see_everybody_by_eights(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
    totals: &mut Totals,
) {
    see_everybody::<lanes::Eight>(place, conditions, moment, notes, answer, totals);
}

#[inline(always)]
fn see_everybody<L: Lanes>(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
    totals: &mut Totals,
) {
    work::<L>(place, conditions, moment, answer);
    for home in place.homes.iter_mut().filter(|h| h.members > 0) {
        keep_house(home, conditions, moment.settings, answer);
        reckon(home, conditions);
    }
    live::<L>(place, conditions, moment, notes, totals);
}

/// Pay by trade, padded so that any number a trade can be is in the table.
fn pay_table(conditions: &Conditions) -> [f32; 8] {
    std::array::from_fn(|t| conditions.pay.get(t).copied().unwrap_or(0.0))
}

/// Everybody works, and brings their pay and their needs home.
#[inline(always)]
fn work<L: Lanes>(place: &mut Place, conditions: &Conditions, moment: &Moment, answer: &mut Answer) {
    let s = moment.settings;
    let pay = pay_table(conditions);
    for home in &mut place.homes {
        (home.earned, home.need, home.members, home.grown) = (0, 0, 0, 0);
    }
    let (mut age, mut practice, mut health): (Shares, Shares, Shares) = Default::default();
    let mut trade: Wholes = [0; MOST];
    let (mut effort_of, mut pay_of, mut need_of): (Wholes, Wholes, Wholes) = Default::default();
    let from = (s.grown * 4) as f32;
    for people in place.people.chunks(L::N) {
        for (k, p) in people.iter().enumerate() {
            age[k] = p.age(moment.quarter) as f32;
            practice[k] = (moment.quarter - p.since as i32) as f32;
            health[k] = p.health as f32;
            trade[k] = p.trade as u32;
        }
        let ages = L::load(&age);
        let child = ages.below(L::all(from));
        let skill = L::all(s.beginner)
            + L::all(1.0 - s.beginner) * (L::load(&practice) * L::all(1.0 / s.learning_quarters)).within(0.0, 1.0);
        let able = L::all(s.work_when_ill) + L::all(1.0 - s.work_when_ill) * (L::load(&health) * L::all(1.0 / FINE));
        let effort = L::choose(child, L::all(0.0), skill * able);
        (effort * L::all(1000.0)).store_whole(&mut effort_of);
        (effort * L::look_up(&pay, L::load_whole(&trade))).store_whole(&mut pay_of);
        let ration = L::all(s.baby_ration)
            + L::all(1.0 - s.baby_ration) * (ages * L::all(0.25 / s.full_ration_age)).within(0.0, 1.0);
        (ration * L::all(1000.0)).store_whole(&mut need_of);
        for (k, p) in people.iter().enumerate() {
            let home = &mut place.homes[p.home as usize];
            let grown = age[k] >= from;
            home.earned += pay_of[k];
            home.need += need_of[k];
            home.members += 1;
            home.grown += grown as u16;
            let t = (p.trade as usize).min(TRADES - 1);
            answer.workers[t] += grown as u32;
            answer.work[t] += effort_of[k] as u64;
        }
    }
}

/// Buys up to `wanted` thousandths at `price` a thousand with at most
/// `purse`. Gives what was got and what it cost.
fn buy(wanted: u32, price: u32, purse: i64) -> (u32, i64) {
    if price == 0 {
        return (wanted, 0);
    }
    let affordable = purse.max(0) * 1000 / price as i64;
    let got = (wanted as i64).min(affordable);
    (got as u32, (got * price as i64 + 999) / 1000)
}

/// Farthings a quarter's food and firewood cost a home.
fn cost_of_living(home: &Home, conditions: &Conditions) -> i64 {
    (home.need as i64 * (conditions.food_price + conditions.firewood_price) as i64 / 1000).max(1)
}

/// The home takes in its pay, buys and eats: first the food it lacks, then
/// firewood, then food to keep, then goods if it can spare the coins.
fn keep_house(home: &mut Home, conditions: &Conditions, s: &Settings, answer: &mut Answer) {
    let c = conditions;
    answer.earned += home.earned as i64;
    home.coins += home.earned as i64;
    home.food -= home.food / s.spoils_one_in;
    let living = cost_of_living(home, c);

    let (food, cost) = buy(home.need.saturating_sub(home.food), c.food_price, home.coins);
    home.food += food;
    home.coins -= cost;
    let eaten = home.need.min(home.food);
    home.food -= eaten;
    home.fed = eaten as f32 / home.need.max(1) as f32;

    let (wood, wood_cost) = buy(home.need, c.firewood_price, home.coins);
    home.coins -= wood_cost;
    home.warm = wood as f32 / home.need.max(1) as f32;

    let to_keep = (home.need as f32 * s.food_kept) as u32;
    let (more, more_cost) = buy(to_keep.saturating_sub(home.food), c.food_price, home.coins - living);
    home.food += more;
    home.coins -= more_cost;

    let spare = home.coins - (living as f32 * s.coins_kept) as i64;
    let goods = if spare > 0 { (spare as f32 * s.spent_beyond) as i64 / c.goods_price.max(1) as i64 } else { 0 };
    let goods_cost = goods * c.goods_price as i64;
    home.coins -= goods_cost;

    answer.food_bought += (food + more) as u64;
    answer.food_spent += cost + more_cost;
    answer.firewood_bought += wood as u64;
    answer.firewood_spent += wood_cost;
    answer.goods_bought += goods as u64;
    answer.goods_spent += goods_cost;
}

/// What the home holds: how long it could live on it, and how much a head.
pub(crate) fn reckon(home: &mut Home, conditions: &Conditions) {
    let held = (home.coins + home.food as i64 * conditions.food_price as i64 / 1000) as f32;
    home.quarters = held / cost_of_living(home, conditions) as f32;
    home.a_head = held / home.members.max(1) as f32;
}

/// What satisfaction is judged from, for several people at once.
#[derive(Default)]
struct Seen {
    fed: Shares,
    warm: Shares,
    quarters: Shares,
    a_head: Shares,
    children: Shares,
    grief: Shares,
    schooling: Shares,
    trade: Wholes,
    /// 1 for the married, and for children (who have their parents).
    settled: Shares,
}

impl Seen {
    #[inline(always)]
    fn take(&mut self, k: usize, p: &Person, home: &Home, child: bool) {
        self.fed[k] = home.fed;
        self.warm[k] = home.warm;
        self.quarters[k] = home.quarters;
        self.a_head[k] = home.a_head;
        self.children[k] = p.children as f32;
        self.grief[k] = p.grief as f32 * (1.0 / COARSE);
        self.schooling[k] = p.schooling as f32;
        self.trade[k] = p.trade as u32;
        self.settled[k] = ((p.spouse != NOBODY) | child) as u32 as f32;
    }
}

/// The parts of satisfaction besides health, each from 0 to 1.
struct Parts<L> {
    provided: L,
    security: L,
    family: L,
    standing: L,
}

#[inline(always)]
fn parts<L: Lanes>(seen: &Seen, usual: &Usual, pay: &[f32; 8], s: &Settings) -> Parts<L> {
    let all = L::all;
    let provided = L::load(&seen.fed) * (all(1.0 - s.warmth_counts) + all(s.warmth_counts) * L::load(&seen.warm));
    let quarters = L::load(&seen.quarters);
    let security = quarters / (quarters + all(s.half_secure));
    let children = L::load(&seen.children);
    let family = all(s.alone)
        + all(s.married - s.alone) * L::load(&seen.settled)
        + all(s.children_add) * children / (children + all(2.0))
        - all(s.grief_takes) * L::load(&seen.grief);
    let (wealth, trade, learning) = s.standing;
    let a_head = L::load(&seen.a_head);
    let earns = L::look_up(pay, L::load_whole(&seen.trade));
    let usual_pay = pay.iter().sum::<f32>() / TRADES as f32;
    let taught = L::load(&seen.schooling);
    let standing = all(wealth) * a_head / (a_head + all(usual.a_head.max(1.0)))
        + all(trade) * earns / (earns + all(usual_pay.max(1.0)))
        + all(learning) * taught / (taught + all(s.half_schooled));
    Parts {
        provided: provided.within(0.0, 1.0),
        security: security.within(0.0, 1.0),
        family: family.within(0.0, 1.0),
        standing: standing.within(0.0, 1.0),
    }
}

fn fine(x: f32) -> u16 {
    (x * FINE + 0.5) as u16
}

/// How a part feels: a half if it is as usual, more or less by how far it is
/// from what the person is used to and from what is usual around them.
#[inline(always)]
fn judged<L: Lanes>(x: L, used: L, usual: f32) -> L {
    (L::all(0.5) + x - L::all(0.5) * (used + L::all(usual))).within(0.0, 1.0)
}

/// What they are used to afterwards.
#[inline(always)]
fn gets_used<L: Lanes>(used: L, x: L, s: &Settings) -> L {
    let change = x - used;
    used + change * L::choose(change.below(L::all(0.0)), L::all(s.used_down), L::all(s.used_up))
}

/// Health, illness, who is born and who dies, satisfaction, and what people
/// are used to.
#[inline(always)]
fn live<L: Lanes>(place: &mut Place, conditions: &Conditions, moment: &Moment, notes: &mut Notes, totals: &mut Totals) {
    let (s, tables, quarter) = (moment.settings, moment.tables, moment.quarter);
    let all = L::all;
    let (zero, one) = (all(0.0), all(1.0));
    let pay = pay_table(conditions);
    let from = s.grown * 4;
    notes.dying.clear();
    notes.mothers.clear();

    let mut seen = Seen::default();
    let (mut id, mut years): (Wholes, Wholes) = Default::default();
    let (mut health, mut wife, mut thrift, mut ambition): (Shares, Shares, Shares, Shares) = Default::default();
    let (mut used_s, mut used_f, mut used_st): (Shares, Shares, Shares) = Default::default();
    let mut out: [Wholes; 11] = Default::default();
    let mut sums = Totals::default();
    let mut a_head = 0u64;
    let mut wives = 0;

    let homes = &place.homes;
    for (batch, people) in place.people.chunks_mut(L::N).enumerate() {
        for (k, p) in people.iter().enumerate() {
            let home = &homes[p.home as usize];
            let age = p.age(quarter);
            id[k] = p.id;
            years[k] = (age as u32 / 4).min(crate::settings::OLDEST as u32);
            health[k] = p.health as f32 * (1.0 / FINE);
            wife[k] = (p.female & (p.spouse != NOBODY)) as u32 as f32;
            thrift[k] = p.thrift as f32 * (1.0 / COARSE);
            ambition[k] = p.ambition as f32 * (1.0 / COARSE);
            used_s[k] = p.used_security as f32 * (1.0 / FINE);
            used_f[k] = p.used_family as f32 * (1.0 / FINE);
            used_st[k] = p.used_standing as f32 * (1.0 / FINE);
            seen.take(k, p, home, age < from);
        }
        let ids = L::load_whole(&id);
        let ages = L::load_whole(&years);

        // Health goes toward where food, warmth and age put it; an illness
        // takes a share of it.
        let sound = L::look_up(&tables.sound_health, ages);
        let fed = L::load(&seen.fed);
        let enough = ((fed - all(s.starving)) * all(1.0 / (1.0 - s.starving))).within(0.0, 1.0);
        let goal = sound * enough * (one - all(s.cold) * (one - L::load(&seen.warm)));
        let was = L::load(&health);
        let mended = was + all(s.mending) * (goal - was);
        let ill_chance = all(s.illness * conditions.illness) * (all(2.0) - was);
        let ill = moment.luck.draws::<L>(ids, Ask::Ill).below(ill_chance);
        let now = L::choose(ill, mended * all(1.0 - s.illness_takes), mended).within(0.0, 1.0);

        // Death, likelier the further health is below a sound person's.
        let below = (one - now / sound).max(zero);
        let frailty = all(s.frailty_base) + below * (all(s.frailty_slope) + all(s.frailty_steep) * below);
        let dies = moment.luck.draws::<L>(ids, Ask::Dies).below(L::look_up(&tables.death, ages) * frailty);

        // Birth.
        let (none_at, full_at) = s.fertile_health;
        let fertile = ((now - all(none_at)) * all(1.0 / (full_at - none_at))).within(0.0, 1.0);
        let is_wife = zero.below(L::load(&wife));
        let chance = L::look_up(&tables.birth, ages) * fertile;
        let gives_birth = L::both(is_wife, moment.luck.draws::<L>(ids, Ask::Birth).below(chance));
        let gives_birth = L::both(gives_birth, L::not(dies));

        // Satisfaction: food, warmth and health against need; the rest half
        // against what the person is used to, half against the neighbours.
        let part = parts::<L>(&seen, &place.usual, &pay, s);
        let used = [L::load(&used_s), L::load(&used_f), L::load(&used_st)];
        let weights = [all(s.weights.0) + L::load(&thrift), all(s.weights.1), all(s.weights.2) + L::load(&ambition)];
        let rest = (weights[0] * judged(part.security, used[0], place.usual.security)
            + weights[1] * judged(part.family, used[1], place.usual.family)
            + weights[2] * judged(part.standing, used[2], place.usual.standing))
            / (weights[0] + weights[1] + weights[2]);
        let satisfaction = part.provided * now * rest;

        let (fine, coarse) = (all(FINE), all(COARSE));
        let results = [
            now * fine,
            satisfaction * fine,
            gets_used(used[0], part.security, s) * fine,
            gets_used(used[1], part.family, s) * fine,
            gets_used(used[2], part.standing, s) * fine,
            part.provided * coarse,
            part.security * coarse,
            part.family * coarse,
            part.standing * coarse,
            // (rounded down, so that it fades away in the end)
            (L::load(&seen.grief) * all(s.grief_left) * coarse - all(0.5)).max(zero),
            L::load(&seen.a_head),
        ];
        for (result, to) in results.into_iter().zip(&mut out) {
            result.store_whole(to);
        }
        for (k, p) in people.iter_mut().enumerate() {
            p.health = out[0][k] as u16;
            p.satisfaction = out[1][k] as u16;
            p.used_security = out[2][k] as u16;
            p.used_family = out[3][k] as u16;
            p.used_standing = out[4][k] as u16;
            p.provided = out[5][k] as u8;
            p.security = out[6][k] as u8;
            p.family = out[7][k] as u8;
            p.standing = out[8][k] as u8;
            p.grief = out[9][k] as u8;

            let grown = (p.age(quarter) >= from) as u64;
            sums.grown += grown;
            sums.health += grown * p.health as u64;
            sums.satisfaction += grown * p.satisfaction as u64;
            sums.provided += grown * p.provided as u64;
            sums.security += grown * p.security as u64;
            sums.family += grown * p.family as u64;
            sums.standing += grown * p.standing as u64;
            a_head += grown * out[10][k] as u64;
            sums.hungry += (seen.fed[k] < 0.9) as u64;
        }
        let here = (1u32 << people.len()) - 1;
        let first = (batch * L::N) as u32;
        sums.ill += (L::bits(ill) & here).count_ones() as u64;
        wives += (L::bits(is_wife) & here).count_ones();
        note(L::bits(dies) & here, first, &mut notes.dying);
        note(L::bits(gives_birth) & here, first, &mut notes.mothers);
    }
    place.wives = wives;
    if sums.grown > 0 {
        place.usual = Usual {
            security: sums.average_security() as f32,
            family: sums.average_family() as f32,
            standing: sums.average_standing() as f32,
            a_head: (a_head as f64 / sums.grown as f64) as f32,
        };
    }
    totals.add(&sums);
}

/// Adds the people whose bit is set, numbered from `first`.
#[inline(always)]
fn note(mut bits: u32, first: u32, list: &mut Vec<u32>) {
    while bits != 0 {
        list.push(first + bits.trailing_zeros());
        bits &= bits - 1;
    }
}

/// Gives the people of a new place what they would be used to had they long
/// lived as they do now, and the place what is usual in it.
pub(crate) fn settle_in(place: &mut Place, conditions: &Conditions, moment: &Moment) {
    let s = moment.settings;
    let pay = pay_table(conditions);
    work::<f32>(place, conditions, moment, &mut Answer::default());
    for home in &mut place.homes {
        (home.fed, home.warm) = (1.0, 1.0);
        reckon(home, conditions);
    }
    let from = s.grown * 4;
    let is_grown = |p: &Person| p.age(moment.quarter) >= from;
    let grown = place.people.iter().filter(|p| is_grown(p)).count().max(1) as f32;
    let a_head = place.people.iter().filter(|p| is_grown(p)).map(|p| place.homes[p.home as usize].a_head).sum::<f32>();
    let mut usual = Usual { a_head: a_head / grown, ..Usual::default() };
    let mut seen = Seen::default();
    for p in &mut place.people {
        seen.take(0, p, &place.homes[p.home as usize], p.age(moment.quarter) < from);
        let part = parts::<f32>(&seen, &usual, &pay, s);
        (p.used_security, p.used_family, p.used_standing) =
            (fine(part.security), fine(part.family), fine(part.standing));
        if is_grown(p) {
            usual.security += part.security / grown;
            usual.family += part.family / grown;
            usual.standing += part.standing / grown;
        }
    }
    place.usual = usual;
    place.wives = place.people.iter().filter(|p| p.female && p.spouse != NOBODY).count() as u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_home_never_spends_more_than_it_has_and_eats_before_it_buys_goods() {
        let (conditions, s) = (Conditions::default(), Settings::default());
        for coins in [0, 1, 59, 60, 61, 200, 1000, 100_000] {
            let mut answer = Answer::default();
            let mut home = Home { coins, need: 3000, members: 3, ..Home::default() };
            keep_house(&mut home, &conditions, &s, &mut answer);
            assert!(home.coins >= 0);
            assert_eq!(coins, home.coins + answer.spent());
            assert_eq!(answer.food_bought, home.food as u64 + (home.fed as f64 * 3000.0).round() as u64);
            assert!(answer.goods_bought == 0 || (home.fed == 1.0 && home.warm == 1.0));
            assert_eq!(home.fed == 1.0, coins >= 180);
        }
    }

    #[test]
    fn a_home_with_food_in_store_eats_it_when_it_has_no_coins() {
        let mut home = Home { food: 12_000, need: 3000, members: 3, ..Home::default() };
        keep_house(&mut home, &Conditions::default(), &Settings::default(), &mut Answer::default());
        assert_eq!((home.fed, home.warm), (1.0, 0.0));
        assert_eq!(home.food, 12_000 - 1000 - 3000); // a twelfth spoiled
    }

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
}
