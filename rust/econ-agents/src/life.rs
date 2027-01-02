//! A quarter of life in one place.
//!
//! Its people work, each home buys and eats, and then each person's health,
//! luck and satisfaction are worked out. Who is born and who dies is only
//! noted here; `kin` carries it out once everybody has been seen, so that the
//! order they are taken in can't matter. Then everybody decides (`decide`),
//! and what they asked for is granted as far as there is room (`settle`).

use crate::conditions::{Answer, Conditions, Payment};
use crate::crime;
use crate::decide::{self, Around, Weighed};
use crate::finding::{AtHome, Named};
use crate::kin;
use crate::lanes::{self, Lanes, Wholes};
use crate::luck::{Ask, Luck};
use crate::marrying;
use crate::moving;
use crate::person::{Person, Words, APPRENTICED, COARSE, FINE, KEEPS, NOBODY, NOTHING, NO_OFFICE, STUDYING, TRADES};
use crate::place::{Home, Place, Usual, LODGERS_A_HOME};
use crate::satisfaction::{self, by_trade, cost_of_living, esteem, frailty, gets_used, schooled, Measure};
use crate::settings::{Settings, Tables};
use crate::settle;
use crate::totals::Totals;

/// What is the same for everybody in a quarter.
pub(crate) struct Moment<'a> {
    pub settings: &'a Settings,
    pub tables: &'a Tables,
    pub luck: Luck,
    pub quarter: i32,
}

/// What a home's people need to know of it, as numbers side by side, so that
/// eight people's homes can be turned round at once (`Lanes::turn_round`).
pub(crate) type HomeRow = [f32; 8];

/// The rows of the homes of several people.
#[inline(always)]
pub(crate) fn homes_of<L: Lanes>(people: &[Person], rows: &[HomeRow]) -> [L; 8] {
    L::turn_round_shares(std::array::from_fn(|k| &rows[people.get(k).map_or(0, |p| p.home as usize)]))
}

/// Which of the lanes hold a person: all but at the end of a place.
#[inline(always)]
pub(crate) fn here(people: &[Person]) -> u32 {
    (1u32 << people.len()) - 1
}

/// Lists filled anew for each place, kept to save asking for memory.
#[derive(Default)]
pub(crate) struct Notes {
    /// Who dies and who gives birth, by their number in the place, in order.
    pub dying: Vec<u32>,
    pub mothers: Vec<u32>,
    /// Who asks for a healer, and for the trade on their mind.
    pub asking_healer: Vec<u32>,
    pub asking_trade: Vec<u32>,
    pub asking_move: Vec<u32>,
    /// Who asks for a seat at school, who stays there and who leaves it, and
    /// the children who will be grown when the next quarter begins.
    pub asking_school: Vec<u32>,
    pub staying_at_school: Vec<u32>,
    pub leaving_school: Vec<u32>,
    pub coming_of_age: Vec<u32>,
    /// The homes of those who ask to move.
    pub marked: Vec<bool>,
    pub queue: Vec<(u64, u32)>,
    /// The homes that couldn't buy all the food they need.
    hungry: Vec<Hungry>,
    pub homes: Vec<HomeRow>,
    /// What everybody in the place weighs alike.
    pub weighed: Option<Weighed>,
    /// What this quarter's homes hold, on average.
    pub usual: Usual,
    /// Who lives where, from the time the dead have been seen to.
    pub at_home: AtHome,
    pub kin: kin::Lists,
    pub singles: marrying::Lists,
}

/// Lives the quarter in `place`, eight people at a time if `eight`.
pub(crate) fn live_a_quarter(
    place: &mut Place,
    conditions: &Conditions,
    around: &Around,
    moment: &Moment,
    eight: bool,
    notes: &mut Notes,
    totals: &mut Totals,
) -> Answer {
    let mut answer = Answer::default();
    moving::come_and_go(place, moment, &mut notes.kin.named, &mut answer);
    for_everybody(Step::Live, eight, place, conditions, moment, notes, &mut answer, totals);
    settle::hear_of_pay(place, conditions, moment.settings);
    let news = moving::news(place, around, moment);
    notes.weighed = Some(Weighed::of(place, conditions, around, news, moment.settings));
    kin::births(place, conditions, moment, notes, &mut answer);
    crime::kill(place, &conditions.killed, &mut notes.kin.named, &mut notes.dying);
    kin::deaths(place, moment, notes, &mut answer, totals);
    for_everybody(Step::Decide, eight, place, conditions, moment, notes, &mut answer, totals);
    crime::rob(place, conditions, moment, notes, &mut answer);
    settle::healer(place, conditions, moment, notes, &mut answer);
    settle::trades(place, conditions, moment, notes, &mut answer);
    settle::school(place, conditions, moment, notes, &mut answer);
    settle::come_of_age(place, conditions, moment, notes, &answer);
    for_everybody(Step::LookAround, eight, place, conditions, moment, notes, &mut answer, totals);
    marrying::weddings(place, conditions, moment, notes, &mut answer);
    moving::ask(place, moment, notes, &mut answer);
    totals.count(&answer);
    totals.people += place.people.len() as u64;
    for home in &place.homes {
        totals.coins_held += home.coins;
        totals.food_held += home.food as u64;
    }
    answer
}

/// The parts of a quarter in which everybody (or everybody single) is gone
/// over.
#[derive(Clone, Copy)]
enum Step {
    Live,
    Decide,
    LookAround,
}

#[allow(clippy::too_many_arguments)]
fn for_everybody(
    step: Step,
    eight: bool,
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
    totals: &mut Totals,
) {
    #[cfg(target_arch = "x86_64")]
    if eight {
        assert!(lanes::can_take_eight());
        // Sound: the processor has just been asked.
        return unsafe { by_eights(step, place, conditions, moment, notes, answer, totals) };
    }
    let _ = eight;
    go_over::<f32>(step, place, conditions, moment, notes, answer, totals);
}

/// (Compiled for AVX2 with all it calls, which is what `Eight` asks for.)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn by_eights(
    step: Step,
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
    totals: &mut Totals,
) {
    go_over::<lanes::Eight>(step, place, conditions, moment, notes, answer, totals);
}

#[inline(always)]
fn go_over<L: Lanes>(
    step: Step,
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
    totals: &mut Totals,
) {
    match step {
        Step::Live => {
            work::<L>(place, conditions, moment, answer);
            make_payments(place, conditions, &mut notes.kin.named, answer);
            keep_houses(place, conditions, moment.settings, notes, answer, totals);
            live::<L>(place, conditions, moment, notes, totals);
        }
        Step::Decide => decide::decide::<L>(place, conditions, moment, notes),
        Step::LookAround => marrying::look_around::<L>(place, moment, notes),
    }
}

/// How much of a practised worker's work those with `practice` quarters in a
/// trade do.
#[inline(always)]
pub(crate) fn skill<L: Lanes>(practice: L, s: &Settings) -> L {
    L::all(s.beginner) + L::all(1.0 - s.beginner) * (practice * L::all(1.0 / s.learning_quarters)).within(0.0, 1.0)
}

/// How much of a sound worker's work those in this health do.
#[inline(always)]
pub(crate) fn able<L: Lanes>(health: L, s: &Settings) -> L {
    L::all(s.work_when_ill) + L::all(1.0 - s.work_when_ill) * health
}

/// How much of a practised worker's work children do who help at home: more
/// from year to year until they are grown.
#[inline(always)]
pub(crate) fn help<L: Lanes>(age: L, s: &Settings) -> L {
    let years = (s.grown - s.helps_from) as f32;
    ((age - L::all(4.0 * s.helps_from as f32)) * L::all(0.25 / years)).within(0.0, 1.0) * L::all(s.helps)
}

/// How much of what a grown person needs those of this `age` (in quarters) do.
#[inline(always)]
pub(crate) fn ration<L: Lanes>(age: L, s: &Settings) -> L {
    let all = L::all;
    all(s.baby_ration) + all(1.0 - s.baby_ration) * (age * all(0.25 / s.full_ration_age)).within(0.0, 1.0)
}

/// Everybody works, and brings their pay and their needs home.
#[inline(always)]
fn work<L: Lanes>(place: &mut Place, conditions: &Conditions, moment: &Moment, answer: &mut Answer) {
    let s = moment.settings;
    let all = L::all;
    let pay = by_trade(&conditions.pay);
    let schooling_does = by_trade(&s.schooling_does);
    let one = all(1.0);
    for home in &mut place.homes {
        (home.earned, home.besides, home.need) = (0, 0, 0);
        (home.members, home.grown, home.keeps) = (0, 0, 0.0);
    }
    let (mut effort_of, mut pay_of, mut need_of): (Wholes, Wholes, Wholes) = Default::default();
    let from = s.grown * 4;
    // (Counted in 65,536ths, and what is left of a farthing is carried on to the
    // next person: a hundredth of a small pay would round to nothing.)
    let (levy, mut owed) = ((conditions.levy as f64 * 65536.0).round() as u64, 0);
    for people in place.people.chunks_mut(L::N) {
        let words = Words::<L>::of(people);
        let age = L::from_whole(words.age(moment.quarter));
        let child = age.below(all(from as f32));
        // The days of a quarter go to work, to rest, to school and to an
        // office; pay is for the usual share of work.
        let busy = words.busy();
        let studies = L::choose(L::same(busy, L::whole(STUDYING as u32)), all(s.study_time), all(0.0));
        let works = (one - words.rests() - studies - L::look_up(&moment.tables.office_takes, words.office()))
            .max(all(0.0))
            * all(1.0 / (1.0 - s.usual_rest));
        let knows = one + L::look_up(&schooling_does, words.trade()) * schooled(words.schooling(), s);
        let effort = skill(words.practice(moment.quarter), s) * works * knows;
        let helps = L::choose(L::same(busy, L::whole(NOTHING as u32)), help(age, s), all(0.0));
        let effort = L::choose(child, helps, effort) * able(words.health(), s);
        let ration = ration(age, s);
        L::store_whole((effort * all(1000.0)).to_whole(), &mut effort_of);
        L::store_whole((effort * L::look_up(&pay, words.trade())).to_whole(), &mut pay_of);
        L::store_whole((ration * all(1000.0)).to_whole(), &mut need_of);
        for (k, p) in people.iter_mut().enumerate() {
            let home = &mut place.homes[p.home as usize];
            let grown = p.age(moment.quarter) >= from;
            let paid = pay_of[k].min(u16::MAX as u32);
            owed += paid as u64 * levy;
            let taken = (owed >> 16) as u32;
            owed &= 0xFFFF;
            answer.levied += taken as i64;
            p.earned = (paid - taken) as u16;
            home.earned += p.earned as u32;
            home.keeps += if grown { p.keeps as f32 } else { 0.0 };
            home.need += need_of[k];
            home.members += 1;
            home.grown += grown as u16;
            let t = (p.trade as usize).min(TRADES - 1);
            answer.workers[t] += grown as u32;
            answer.apprentices[t] += (!grown && p.busy == APPRENTICED) as u32;
            answer.work[t] += effort_of[k] as u64;
        }
    }
    for home in &mut place.homes {
        home.keeps = home.keeps * (1.0 / KEEPS) / home.grown.max(1) as f32;
    }
    (place.workers, place.apprentices) = (answer.workers, answer.apprentices);
}

/// Coins to and from the homes of those who are named, in the order they are
/// listed. What is taken can come out of this quarter's pay.
fn make_payments(place: &mut Place, conditions: &Conditions, named: &mut Named, answer: &mut Answer) {
    let payments = &conditions.payments;
    if payments.is_empty() {
        return;
    }
    named.fill(payments.iter().enumerate().map(|(i, payment)| (payment.person, i as u32)));
    let mut home_of = vec![None; payments.len()];
    for p in place.people.iter().filter(|p| named.may_have_any([p.id])) {
        named.noted(p.id).for_each(|i| home_of[i] = Some(p.home));
    }
    for (payment, home) in payments.iter().zip(home_of) {
        let mut made = 0;
        if let Some(home) = home.map(|home| &mut place.homes[home as usize]) {
            made = payment.coins.max(-(home.coins + home.earned as i64));
            // (below 0 for a moment, if it comes out of the pay)
            home.coins += made;
            if payment.lasting {
                home.besides = (home.besides as i64 + made).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            }
        }
        answer.given += made.max(0);
        answer.taken += (-made).max(0);
        if made != payment.coins {
            answer.unpaid.push(Payment { coins: payment.coins - made, ..*payment });
        }
    }
}

/// Buys up to `wanted` thousandths at `price` a thousand with at most
/// `purse`. Gives what was got and what it cost.
fn buy(wanted: u32, price: u32, purse: i64) -> (u32, i64) {
    let price = price as i64;
    // (dividing is slow, and most can pay for all they want)
    let got = if purse * 1000 >= wanted as i64 * price {
        wanted as i64
    } else {
        (purse.max(0) * 1000 / price.max(1)).min(wanted as i64)
    };
    (got as u32, (got * price + 999) / 1000)
}

/// Shares of the need for food and firewood that a home met, and the food it
/// still lacks, in thousandths of what a grown person eats in a quarter.
struct Met {
    fed: f32,
    warm: f32,
    lacks: u32,
}

/// A home that lacks food.
struct Hungry {
    fed: f32,
    number: u32,
    lacks: u32,
}

/// Shares `relief` (food for so many grown people) out among the homes that are
/// `hungry`: first to the hungriest, until they are fed as well as the next, and
/// then to all of these alike. Each home's row is told how it is fed now.
fn relieve(
    hungry: &mut [Hungry],
    relief: u32,
    homes: &[Home],
    rows: &mut [HomeRow],
    answer: &mut Answer,
    totals: &mut Totals,
) {
    hungry.sort_unstable_by(|a, b| a.fed.total_cmp(&b.fed).then(a.number.cmp(&b.number)));
    let mut left = relief as u64 * 1000;
    // How well those who get any are fed in the end.
    let (mut fed, mut need, mut eaten) = (1.0, 0.0f64, 0.0f64);
    for (i, home) in hungry.iter().enumerate() {
        let needs = homes[home.number as usize].need;
        need += needs as f64;
        eaten += (needs - home.lacks) as f64;
        let next = hungry.get(i + 1).map_or(1.0, |next| next.fed as f64);
        if need * next - eaten >= left as f64 {
            fed = (eaten + left as f64) / need;
            break;
        }
    }
    for home in hungry {
        let Home { need, members, .. } = homes[home.number as usize];
        let wanted = if fed < 1.0 { (fed * need as f64) as u32 } else { need };
        let gets = (wanted.saturating_sub(need - home.lacks) as u64).min(left);
        if gets == 0 {
            continue;
        }
        left -= gets;
        answer.relief_used += gets;
        answer.relieved += members as u32;
        let now = if gets == home.lacks as u64 { 1.0 } else { 1.0 - (home.lacks - gets as u32) as f32 / need as f32 };
        rows[home.number as usize][0] = now;
        totals.hungry -= if home.fed < ENOUGH && now >= ENOUGH { members as u64 } else { 0 };
    }
}

/// Those with less than this share of the food they need count as hungry.
const ENOUGH: f32 = 0.9;

/// The home takes in its pay, buys and eats: first the food it lacks, then
/// firewood, then food to keep, then goods for part of what it holds beyond
/// what its people would keep.
fn keep_house(home: &mut Home, conditions: &Conditions, s: &Settings, answer: &mut Answer) -> Met {
    let c = conditions;
    answer.earned += home.earned as i64;
    home.coins += home.earned as i64;
    home.food -= home.food / s.spoils_one_in;
    home.goods -= home.goods / s.goods_wear_one_in;
    let living = cost_of_living(home.need, c);

    let (food, cost) = buy(home.need.saturating_sub(home.food), c.food_price, home.coins);
    home.food += food;
    home.coins -= cost;
    let eaten = home.need.min(home.food);
    home.food -= eaten;

    let (wood, wood_cost) = buy(home.need, c.firewood_price, home.coins);
    home.coins -= wood_cost;

    let to_keep = (home.need as f32 * s.food_kept) as u32;
    let (more, more_cost) = buy(to_keep.saturating_sub(home.food), c.food_price, home.coins - living);
    home.food += more;
    home.coins -= more_cost;

    let spare = home.coins - (living as f32 * home.keeps) as i64;
    let price = c.goods_price.max(1) as i64;
    let goods = if spare > 0 { (spare as f32 * s.spent_beyond) as i64 / price } else { 0 };
    let goods_cost = goods * c.goods_price as i64;
    home.coins -= goods_cost;
    home.goods = (home.goods as i64 + goods * 100).min(u32::MAX as i64) as u32;

    answer.food_bought += (food + more) as u64;
    answer.food_spent += cost + more_cost;
    answer.firewood_bought += wood as u64;
    answer.firewood_spent += wood_cost;
    answer.goods_bought += goods as u64;
    answer.goods_spent += goods_cost;
    let share = |of: u32| if of == home.need { 1.0 } else { of as f32 / home.need as f32 };
    Met { fed: share(eaten), warm: share(wood), lacks: home.need - eaten }
}

/// What `live` needs to know of a home: how it is fed and warmed, the
/// quarters it could live on what it holds, and what it holds (in farthings)
/// and the goods it owns (in pieces) a head.
fn reckon(home: &Home, met: &Met, conditions: &Conditions) -> HomeRow {
    let held = (home.coins + home.food as i64 * conditions.food_price as i64 / 1000) as f32;
    let quarters = held / cost_of_living(home.need, conditions) as f32;
    let one_member = 1.0 / home.members.max(1) as f32;
    let goods = home.goods as f32 * 0.01;
    [met.fed, met.warm, quarters, held * one_member, goods * one_member, 0.0, 0.0, 0.0]
}

/// Every home keeps house, and leaves in `notes` what its people need to know
/// of it.
fn keep_houses(
    place: &mut Place,
    conditions: &Conditions,
    s: &Settings,
    notes: &mut Notes,
    answer: &mut Answer,
    totals: &mut Totals,
) {
    notes.homes.clear();
    let (mut grown, mut a_head, mut goods) = (0.0f64, 0.0f64, 0.0f64);
    (place.households, place.lodgers) = (0, 0);
    notes.hungry.clear();
    for (number, home) in place.homes.iter_mut().enumerate() {
        if home.members == 0 {
            notes.homes.push([0.0; 8]);
            continue;
        }
        *if home.lodges { &mut place.lodgers } else { &mut place.households } += 1;
        let met = keep_house(home, conditions, s, answer);
        let row = reckon(home, &met, conditions);
        notes.homes.push(row);
        if met.lacks > 0 {
            notes.hungry.push(Hungry { fed: met.fed, number: number as u32, lacks: met.lacks });
        }
        totals.hungry += if met.fed < ENOUGH { home.members as u64 } else { 0 };
        grown += home.grown as f64;
        a_head += home.grown as f64 * row[3] as f64;
        goods += home.grown as f64 * row[4] as f64;
    }
    if conditions.relief > 0 {
        relieve(&mut notes.hungry, conditions.relief, &place.homes, &mut notes.homes, answer, totals);
    }
    answer.lodgers = place.lodgers;
    place.households += place.lodgers.div_ceil(LODGERS_A_HOME);
    // (told to its people next quarter, with the other averages)
    let grown = grown.max(1.0);
    notes.usual = Usual { a_head: (a_head / grown) as f32, goods: (goods / grown) as f32, ..place.usual };
}

/// Security, family, standing and rest, each from 0 to 1. `office` is what
/// theirs adds to standing, and `rest_gives` what a day's rest does.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn parts<L: Lanes>(
    people: &Words<L>,
    home: &[L; 8],
    age: L,
    esteem: L,
    office: L,
    rest_gives: f32,
    usual: &Usual,
    s: &Settings,
) -> [L; 4] {
    let all = L::all;
    let [_, _, quarters, a_head, goods, ..] = *home;
    let single = L::same(people.spouse(), L::whole(NOBODY));
    let family = L::choose(single, satisfaction::single(age, s), all(s.married))
        + satisfaction::children_add(people.children(), s)
        - all(s.grief_takes) * people.grief();
    let schooled = schooled(people.schooling(), s);
    [
        satisfaction::security(quarters, s).within(0.0, 1.0),
        family.within(0.0, 1.0),
        (satisfaction::standing(a_head, goods, esteem, schooled, usual, s) + office).within(0.0, 1.0),
        satisfaction::rested(people.rests() * all(rest_gives), s),
    ]
}

/// Sums over a place's grown people, several at once.
struct Sums<L: Lanes> {
    grown: L::Whole,
    /// Health, satisfaction, its parts, the days they rest, and grievance.
    of: [L::Whole; 8],
    batches: u32,
}

impl<L: Lanes> Sums<L> {
    #[inline(always)]
    fn new() -> Sums<L> {
        Sums { grown: L::whole(0), of: [L::whole(0); 8], batches: 0 }
    }

    #[inline(always)]
    fn add(&mut self, grown: L::Yes, of: [L::Whole; 8], totals: &mut Totals) {
        self.grown = L::plus(self.grown, L::only(grown, L::whole(1)));
        for (sum, x) in self.of.iter_mut().zip(of) {
            *sum = L::plus(*sum, L::only(grown, x));
        }
        self.batches += 1;
        // (before the largest of them, 65,535 a person, could run over)
        if self.batches == 60_000 {
            self.pour_into(totals);
        }
    }

    #[inline(always)]
    fn pour_into(&mut self, totals: &mut Totals) {
        totals.grown += L::sum(self.grown);
        let to = [
            &mut totals.health,
            &mut totals.satisfaction,
            &mut totals.provided,
            &mut totals.security,
            &mut totals.family,
            &mut totals.standing,
            &mut totals.rests,
            &mut totals.grievance,
        ];
        for (total, sum) in to.into_iter().zip(self.of) {
            *total += L::sum(sum);
        }
        *self = Sums::new();
    }
}

/// Health, illness, who is born and who dies, satisfaction, and what people
/// are used to.
#[inline(always)]
fn live<L: Lanes>(place: &mut Place, conditions: &Conditions, moment: &Moment, notes: &mut Notes, totals: &mut Totals) {
    let (s, tables, luck) = (moment.settings, moment.tables, &moment.luck);
    let all = L::all;
    let (zero, one) = (all(0.0), all(1.0));
    let esteem = esteem(&conditions.pay);
    let levy = all(conditions.levy);
    let grief_left = all(s.grief_left.powf(conditions.comfort));
    notes.dying.clear();
    notes.mothers.clear();

    let mut mine = Totals::default();
    let mut sums = Sums::<L>::new();
    let mut wives = 0;
    for (batch, people) in place.people.chunks_mut(L::N).enumerate() {
        let mut words = Words::<L>::of(people);
        let home = homes_of::<L>(people, &notes.homes);
        let [fed, warm, ..] = home;
        let ids = words.id();
        let age = words.age(moment.quarter);
        let years = words.years(moment.quarter);
        let child = L::from_whole(age).below(all((s.grown * 4) as f32));

        // Health goes toward where food, warmth and age put it; an illness
        // takes a share of it.
        let sound = L::look_up(&tables.sound_health, years);
        let enough = ((fed - all(s.starving)) * all(1.0 / (1.0 - s.starving))).within(0.0, 1.0);
        let goal = sound * enough * (one - all(s.cold) * (one - warm));
        let was = words.health();
        let mended = was + all(s.mending) * (goal - was);
        let ill_chance = all(s.illness * conditions.illness) * (all(2.0) - was);
        let ill = luck.draws::<L>(ids, Ask::Ill, 0).below(ill_chance);
        let now = L::choose(ill, mended * all(1.0 - s.illness_takes), mended).within(0.0, 1.0);

        // Death, likelier the further health is below a sound person's.
        let below = (one - now / sound).max(zero);
        let dying = L::look_up(&tables.death, years) * frailty(below, s) + all(conditions.danger);
        let dies = luck.draws::<L>(ids, Ask::Dies, 0).below(dying);

        // Birth.
        let (none_at, full_at) = s.fertile_health;
        let fertile = ((now - all(none_at)) * all(1.0 / (full_at - none_at))).within(0.0, 1.0);
        let married = L::not(L::same(words.spouse(), L::whole(NOBODY)));
        let is_wife = L::both(married, L::same(words.female(), L::whole(1)));
        let chance = L::look_up(&tables.birth, years) * fertile;
        let gives_birth = L::both(is_wife, luck.draws::<L>(ids, Ask::Birth, 0).below(chance));
        let gives_birth = L::both(gives_birth, L::not(dies));

        // Satisfaction: food, warmth and health against need, the rest against
        // what is usual.
        let provided = (fed * (all(1.0 - s.warmth_counts) + all(s.warmth_counts) * warm)).within(0.0, 1.0);
        let looked_up_to = L::look_up(&esteem, words.trade());
        let office = words.office();
        let stands = L::look_up(&tables.office_stands, office);
        let [security, family, standing, rest] =
            parts(&words, &home, L::from_whole(age), looked_up_to, stands, conditions.rest_gives, &place.usual, s);
        let measure = Measure::of(&words, s);
        let satisfaction = provided * now * measure.together([security, family, standing, rest], &place.usual);

        let health = (now * all(FINE)).to_whole();
        let satisfaction = (satisfaction * all(FINE)).to_whole();
        let coarse = [provided, security, family, standing].map(|x| (x * all(COARSE)).to_whole());
        let [used_security, used_family, used_standing, used_rest] = measure.used;
        // (rounded down, so that it fades away in the end)
        let grief = (words.grief() * grief_left * all(COARSE) - all(0.5)).max(zero).to_whole();
        // Being governed. (A child isn't asked.)
        let adds = levy * satisfaction::grieves(fed, [security, family, standing, rest], measure.used, s);
        let adds = adds * L::choose(L::same(office, L::whole(NO_OFFICE as u32)), one, all(s.grieves_in_office));
        let feels = (words.grievance() * all(s.grievance_left) + L::choose(child, zero, adds)).min(one);
        let grievance = (feels * all(COARSE) - all(0.5)).max(zero).to_whole();
        words.set_grievance(grievance);
        words.set_health_and_satisfaction(health, satisfaction);
        words.set_used([
            gets_used(used_security, security, s),
            gets_used(used_family, family, s),
            gets_used(used_standing, standing, s),
            gets_used(used_rest, rest, s),
        ]);
        words.set_parts(coarse);
        words.set_grief(grief);
        let rests = (words.rests() * all(COARSE)).to_whole();
        words.put_back(people);

        let [provided, security, family, standing] = coarse;
        let of = [health, satisfaction, provided, security, family, standing, rests, grievance];
        sums.add(L::not(child), of, &mut mine);
        let here = here(people);
        let first = (batch * L::N) as u32;
        mine.ill += (L::bits(ill) & here).count_ones() as u64;
        wives += (L::bits(is_wife) & here).count_ones();
        note(L::bits(dies) & here, first, &mut notes.dying);
        note(L::bits(gives_birth) & here, first, &mut notes.mothers);
    }
    sums.pour_into(&mut mine);
    place.wives = wives;
    if mine.grown > 0 {
        place.usual = Usual {
            security: mine.average_security() as f32,
            family: mine.average_family() as f32,
            standing: mine.average_standing() as f32,
            rest: mine.average_rest() as f32,
            rest_gives: conditions.rest_gives,
            grievance: mine.average_grievance() as f32,
            ..notes.usual
        };
    }
    totals.add(&mine);
}

/// Adds the people whose bit is set, numbered from `first`.
#[inline(always)]
pub(crate) fn note(mut bits: u32, first: u32, list: &mut Vec<u32>) {
    while bits != 0 {
        list.push(first + bits.trailing_zeros());
        bits &= bits - 1;
    }
}

/// Gives the people of a new place what they would be used to had they long
/// lived as they do now, and the place what is usual in it.
pub(crate) fn settle_in(place: &mut Place, conditions: &Conditions, moment: &Moment) {
    let s = moment.settings;
    let esteem = esteem(&conditions.pay);
    work::<f32>(place, conditions, moment, &mut Answer::default());
    let provided = Met { fed: 1.0, warm: 1.0, lacks: 0 };
    let rows: Vec<HomeRow> = place.homes.iter().map(|home| reckon(home, &provided, conditions)).collect();
    place.pay = conditions.take_home();
    place.told_pay = place.pay;
    let is_grown = |p: &Person| p.age(moment.quarter) >= s.grown * 4;
    let grown = place.people.iter().filter(|p| is_grown(p)).count().max(1) as f32;
    let average =
        |of: usize| place.people.iter().filter(|p| is_grown(p)).map(|p| rows[p.home as usize][of]).sum::<f32>() / grown;
    let mut usual = Usual {
        a_head: average(3),
        goods: average(4),
        rest: s.usual_rest,
        rest_gives: conditions.rest_gives,
        ..Usual::default()
    };
    for p in &mut place.people {
        let is_grown = is_grown(p);
        let looked_up_to = esteem[p.trade as usize];
        let age = p.age(moment.quarter) as f32;
        let parts = parts(
            &Words::<f32>::of(&[*p]),
            &rows[p.home as usize],
            age,
            looked_up_to,
            0.0,
            conditions.rest_gives,
            &usual,
            s,
        );
        [p.used_security, p.used_family, p.used_standing, p.used_rest] = parts.map(|x| (x * FINE + 0.5) as u16);
        if is_grown {
            usual.security += parts[0] / grown;
            usual.family += parts[1] / grown;
            usual.standing += parts[2] / grown;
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
            let mut home = Home { coins, need: 3000, members: 3, keeps: 4.0, ..Home::default() };
            let met = keep_house(&mut home, &conditions, &s, &mut answer);
            assert!(home.coins >= 0);
            assert_eq!(coins, home.coins + answer.spent());
            assert_eq!(answer.food_bought, home.food as u64 + (met.fed as f64 * 3000.0).round() as u64);
            assert!(answer.goods_bought == 0 || (met.fed == 1.0 && met.warm == 1.0));
            assert_eq!(home.goods as u64, answer.goods_bought * 100);
            assert_eq!(met.fed == 1.0, coins >= 180);
        }
    }

    #[test]
    fn a_home_with_food_in_store_eats_it_when_it_has_no_coins() {
        let mut home = Home { food: 12_000, need: 3000, members: 3, ..Home::default() };
        let met = keep_house(&mut home, &Conditions::default(), &Settings::default(), &mut Answer::default());
        assert_eq!((met.fed, met.warm), (1.0, 0.0));
        assert_eq!(home.food, 12_000 - 1000 - 3000); // a twelfth spoiled
    }
}
