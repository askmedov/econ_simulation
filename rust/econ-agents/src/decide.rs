//! What each person decides: to see a healer, to save more or less, to change
//! trade, to move, to study, to rest more or less, to marry, to have a child. (Who meets whom is in
//! `marrying`, and births are in `kin`.)
//!
//! One question answers every choice: how satisfied would I be over the
//! years I look ahead to, if I did this? So one rule, `foresee`, scores every
//! option, with only what the option changes put in.
//!
//! Deciding only reads the place and writes nothing but the person's own
//! mind; who gets what they ask for is for `settle` and `moving`. So the order
//! people are taken in can't matter.

use crate::conditions::Conditions;
use crate::lanes::{Lanes, MOST};
use crate::life::{able, help, here, homes_of, note, HomeRow, Moment, Notes};
use crate::luck::Ask;
use crate::marrying::Single;
use crate::moving::{Map, Offers, View, HEARD, MOVES};
use crate::person::{
    Person, Words, APPRENTICED, FARMING, HEALING, NOBODY, NOTHING, NO_OFFICE, STUDYING, TEACHING, TRADES,
};
use crate::place::{Home, Place, Usual};
use crate::satisfaction::{
    by_trade, children_add, cost_of_living, esteem, frailty, rested, schooled, security, standing, wants_family, well,
    ByTrade, Measure,
};
use crate::settings::Settings;

/// Going to school, as a change on somebody's mind: after the places.
pub(crate) const STUDY: u8 = MOVES + HEARD as u8;

/// Which of the draws for how things look (`Ask::Look`) is school's. The others
/// are the trades', in order.
const SCHOOL_LOOKS: usize = 5;

/// What several people know of their lives, whatever they decide.
pub(crate) struct Own<'a, L> {
    s: &'a Settings,
    usual: &'a Usual,
    measure: Measure<L>,
    /// Quarters they look ahead, and 1 over that.
    ahead: L,
    one_ahead: L,
    /// Pieces of goods owned a head.
    goods: L,
    /// The share of their goods that will have worn out and been replaced.
    renewed: L,
    /// Health of a sound person their age (and 1 over it), and the table's
    /// chance of dying in a quarter.
    sound: L,
    one_sound: L,
    death: L,
}

/// What an option changes.
#[derive(Clone, Copy)]
struct Life<L> {
    /// Health missing.
    gap: L,
    /// How well people are in the place, for the illness about, and half the
    /// danger there.
    well: L,
    danger: L,
    /// Farthings they would earn a quarter in full health, on average over
    /// the time they look ahead, and how their trade is looked up to.
    wage: L,
    trade: L,
    /// What their office adds to standing.
    office: L,
    /// Farthings the home holds, and quarters' living it would keep.
    held: L,
    keeps: L,
    /// Farthings the others at home earn, what a quarter's living costs the
    /// home (and 1 over that), and 1 over the price of goods.
    others: L,
    living: L,
    one_living: L,
    one_price: L,
    /// 1 over the members of the home.
    one_member: L,
    family: L,
    /// How much of what schooling can give they have.
    schooled: L,
    rested: L,
}

impl<L: Lanes> Own<'_, L> {
    /// How satisfied they expect to be, on average, over the time ahead.
    #[inline(always)]
    fn foresee(&self, life: Life<L>) -> L {
        let (all, s) = (L::all, self.s);
        let (zero, one) = (all(0.0), all(1.0));
        // Ill health mends by the same share each quarter: together that is
        // 1/share quarters of it, spread over the time ahead.
        let health = (self.sound - life.gap * (all(1.0 / s.mending) * self.one_ahead).min(one)) * life.well;
        // A danger is there every quarter, as long as they stay: this is about
        // the share of the time ahead they would live to see.
        let sees = one / (one + life.danger * self.ahead);
        let survives = (one - self.death * frailty(life.gap * self.one_sound, s)) * sees;

        // They save until they hold what they would keep, and spend the rest
        // on goods.
        let income = life.others + life.wage * able(health, s);
        let provided = ((income + life.held * self.one_ahead) * life.one_living).within(0.0, 1.0);
        let in_the_end = life.held + self.ahead * (income - life.living);
        let held = in_the_end.min(life.keeps * life.living).max(zero);
        let spent = ((in_the_end - held) * self.one_ahead).max(zero);
        let bought = spent * life.one_price * life.one_member * all(s.goods_wear_one_in as f32);
        let goods = self.goods + self.renewed * (bought - self.goods);

        let secure = security(held * life.one_living, s);
        let stands = standing(held * life.one_member, goods, life.trade, life.schooled, self.usual, s) + life.office;
        provided
            * health
            * survives.max(zero)
            * self.measure.together([secure, life.family, stands, life.rested], self.usual)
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

/// The share people of this `age` (in quarters) learn of what they are taught.
#[inline(always)]
pub(crate) fn learns<L: Lanes>(age: L, s: &Settings) -> L {
    let (by, least) = s.learns_less;
    let a_quarter = (1.0 - least) / ((by - s.grown as f32) * 4.0);
    (L::all(1.0) - (age - L::all(4.0 * s.grown as f32)) * L::all(a_quarter)).within(least, 1.0)
}

/// What people weigh of a home: what it earns, what a quarter's living costs
/// it, 1 over its members and over its grown people, what it holds (coins and
/// the worth of its food) and the coins alone, the goods it owns a head and
/// the quarters' living it keeps.
///
/// What a lodger's earns is given as less than 0, to tell it apart: they live
/// alone, so nobody else brings anything home. (Nor do they think of what they
/// are paid besides as lasting.)
pub(crate) fn weigh(home: &Home, conditions: &Conditions) -> HomeRow {
    let one_member = 1.0 / home.members.max(1) as f32;
    [
        if home.lodges { LODGES } else { ((home.earned as i64 + home.besides as i64) as f32).max(0.5 * LODGES) },
        cost_of_living(home.need, conditions) as f32,
        one_member,
        1.0 / home.grown.max(1) as f32,
        home.coins as f32 + home.food as f32 * (conditions.food_price as f32 * 0.001),
        home.coins as f32,
        home.goods as f32 * 0.01 * one_member,
        home.keeps,
    ]
}

/// In place of what a home earns, for somebody who lodges: far below what any
/// has to pay.
const LODGES: f32 = -1e9;

/// Where a place stands among the others.
pub(crate) struct Around<'a> {
    /// Its number.
    pub number: usize,
    pub map: &'a Map,
    /// All places as they were last quarter.
    pub views: &'a [View],
}

/// What everybody in a place weighs alike.
pub(crate) struct Weighed {
    told_pay: ByTrade,
    schooling_does: ByTrade,
    /// What a learned trade pays: the better of the two.
    learned_pay: f32,
    esteem: ByTrade,
    /// As in `Life`.
    well: f32,
    danger: f32,
    /// What a day's rest gives.
    rest_gives: f32,
    one_price: f32,
    /// Farthings a quarter's living costs for each 1 of ration.
    living: f32,
    /// A store of food counts for its price: quarters' living it is worth.
    food_share: f32,
    pub offers: Offers,
    /// The place people have only just heard of, where another was talked of
    /// before, as it would be on somebody's mind.
    just_heard: Option<u8>,
}

impl Weighed {
    pub fn of(place: &Place, conditions: &Conditions, around: &Around, news: Option<usize>, s: &Settings) -> Weighed {
        Weighed {
            offers: Offers::of(place, conditions, around, s),
            just_heard: news.map(|slot| MOVES + slot as u8),
            ..Weighed::staying(&place.told_pay, conditions, s)
        }
    }

    /// The same for those who only weigh life in their own place, at the `pay`
    /// they think there is, after the levy.
    pub fn staying(pay: &[f32; TRADES], conditions: &Conditions, s: &Settings) -> Weighed {
        let living = (conditions.food_price + conditions.firewood_price).max(1) as f32;
        Weighed {
            told_pay: by_trade(pay),
            schooling_does: by_trade(&s.schooling_does),
            learned_pay: pay[HEALING].max(pay[TEACHING]),
            esteem: esteem(pay),
            well: well(conditions.illness, s),
            danger: 0.5 * conditions.danger,
            rest_gives: conditions.rest_gives,
            one_price: 1.0 / conditions.goods_price.max(1) as f32,
            living,
            food_share: conditions.food_price as f32 / living * s.food_kept,
            offers: Offers::none(),
            just_heard: None,
        }
    }
}

/// Several people weighing their lives.
pub(crate) struct Weighing<'a, L: Lanes> {
    own: Own<'a, L>,
    as_it_is: Life<L>,
    /// The same, for those who would move together.
    going: Life<L>,
    members_going: L,
    carry_on: L,
    /// What an urge must pass before they make a big change.
    pub threshold: L,
    trade: L::Whole,
    child: L::Yes,
    /// The share of a practised worker's work they would do over the time
    /// ahead in their own trade, and in a new one. (For a child, what it will
    /// do once grown, for as much as that weighs now.)
    skill: L,
    new_skill: L,
    /// The share of their days they rest, the share there is for work and
    /// rest, and what a day's rest gives here.
    rests: L,
    days: L,
    rest_gives: f32,
    /// What they would earn over that time in their own trade if they never
    /// rested: had they not been to school, and with what they know.
    tireless: L,
    skill_a_day: L,
    /// Farthings they earn by helping at home, if a child does.
    helps: L,
    /// The better they would be off for finding a home to marry in, where here
    /// there is none.
    home_to_marry: L,
    /// 1 if they read.
    reads: L::Whole,
    caution: L,
    /// What leaving their place would cost them, and what their grievance would
    /// gain them by it, at most.
    leaving: L,
    grievance: L,
    coins: L,
    /// In quarters.
    age: L,
    quarter: L,
    female: L::Yes,
    living_of_one: f32,
    /// The age, in quarters, from which no woman has children.
    past_children: f32,
}

/// A home as those would have it who would move together: a couple or somebody
/// single, with their small children, and their share of what it holds. Other
/// grown people stay behind, with what they earn.
#[inline(always)]
fn going<L: Lanes>(words: &Words<L>, home: &Life<L>, grown: L, weighed: &Weighed) -> (Life<L>, L) {
    let all = L::all;
    let (zero, one) = (all(0.0), all(1.0));
    let married = L::not(L::same(words.spouse(), L::whole(NOBODY)));
    let couple = L::choose(married, all(2.0), one);
    let staying = (grown - couple).max(zero);
    let some_stay = zero.below(staying);
    // (The small children in a home are taken to be theirs, unless they have
    // none and are single: then these are brothers and sisters.)
    let alone = L::both(L::not(married), words.children().below(one));
    let members = one / home.one_member;
    let go = L::choose(alone, one, (members - staying).max(couple));
    let a_grown_one = all(weighed.living);
    let living = L::choose(alone, a_grown_one, (home.living - staying * a_grown_one).max(couple * a_grown_one));
    let partner_earns = L::choose(married, home.others / (grown - one).max(one), zero);
    let go = L::choose(some_stay, go, members);
    let one_member = one / go;
    let living = L::choose(some_stay, living, home.living);
    let going = Life {
        others: L::choose(some_stay, partner_earns, home.others),
        held: home.held * (go * home.one_member).min(one),
        living,
        one_living: one / living,
        one_member,
        ..*home
    };
    (going, go)
}

impl<'a, L: Lanes> Weighing<'a, L> {
    #[inline(always)]
    pub fn of(
        words: &Words<L>,
        home: &[L; 8],
        weighed: &Weighed,
        usual: &'a Usual,
        moment: &Moment<'a>,
    ) -> Weighing<'a, L> {
        let (s, tables, quarter) = (moment.settings, moment.tables, moment.quarter);
        let all = L::all;
        let (zero, one) = (all(0.0), all(1.0));
        let [earned, living, one_member, one_grown, held, coins, goods, keeps] = *home;
        let lodges = earned.below(all(0.75 * LODGES));
        let trade = words.trade();
        let years = words.years(quarter);
        let ahead = all(s.look_ahead.0) + all(s.look_ahead.1 - s.look_ahead.0) * words.patience();
        let one_ahead = one / ahead;
        let sound = L::look_up(&tables.sound_health, years);
        let own = Own {
            s,
            usual,
            measure: Measure::of(words, s),
            ahead,
            one_ahead,
            goods,
            renewed: ahead / (ahead + all(s.goods_wear_one_in as f32)),
            sound,
            one_sound: one / sound,
            death: L::look_up(&tables.death, years),
        };
        let age = L::from_whole(words.age(quarter));
        let child = age.below(all((s.grown * 4) as f32));
        // A child is pictured grown. It will farm, unless it has a master, who
        // will have taught it all there is to learn by then.
        let has_master = L::both(child, L::same(words.busy(), L::whole(APPRENTICED as u32)));
        let will_farm = L::both(child, L::not(has_master));
        let trade = L::only(L::not(will_farm), trade);
        let schooled = schooled(words.schooling(), s);
        let knows = one + L::look_up(&weighed.schooling_does, trade) * schooled;
        let one_usual = all(1.0 / (1.0 - s.usual_rest));
        let office = words.office();
        let days = one - L::look_up(&tables.office_takes, office);
        let rests = words.rests().min(days);
        let works = (days - rests) * one_usual;
        let as_new = skill_ahead(zero, ahead, one_ahead, s);
        let practised = L::choose(will_farm, as_new, skill_ahead(words.practice(quarter), ahead, one_ahead, s));
        let practised = L::choose(child, all(s.childs_future), one) * L::choose(has_master, one, practised);
        let skill = practised * works * knows;
        let pay = L::look_up(&weighed.told_pay, trade);
        let as_it_is = Life {
            gap: (sound - words.health()).max(zero),
            well: all(weighed.well),
            danger: all(weighed.danger),
            wage: pay * skill,
            trade: L::look_up(&weighed.esteem, trade),
            office: L::look_up(&tables.office_stands, office),
            held,
            keeps: keeps + all(weighed.food_share),
            // (below 0 if more is to be paid, as rent, than the others bring home)
            others: L::choose(lodges, zero, earned - words.earned()),
            living,
            one_living: one / living,
            one_price: all(weighed.one_price),
            one_member,
            family: words.family(),
            schooled,
            rested: rested(rests * all(weighed.rest_gives), s),
        };
        let (going, members_going) = going(words, &as_it_is, one / one_grown, weighed);
        // (Their wish to marry has grown to so many times what they see in it. And
        // those with a home of their own have one to marry in.)
        let single = L::same(words.spouse(), L::whole(NOBODY));
        let no_home = L::either(lodges, one_grown.below(all(0.75)));
        let rooted = (words.stayed(quarter) * all(1.0 / s.rooted)).within(0.0, 1.0);
        Weighing {
            carry_on: own.foresee(as_it_is),
            own,
            as_it_is,
            going,
            members_going,
            threshold: L::look_up(&tables.threshold, words.decisiveness()),
            trade,
            child,
            skill,
            new_skill: L::choose(child, all(s.childs_future), as_new * works),
            rests,
            days,
            rest_gives: weighed.rest_gives,
            tireless: pay * practised * one_usual,
            skill_a_day: pay * practised * one_usual * knows,
            helps: L::look_up(&weighed.told_pay, words.trade()) * help(age, s),
            home_to_marry: L::choose(L::both(single, no_home), words.wish(), zero)
                * all((1.0 - s.urge_left) * s.marry_elsewhere),
            reads: words.reads(),
            caution: words.caution(),
            leaving: all(s.leaving) * words.attachment() * rooted
                + L::choose(L::same(office, L::whole(NO_OFFICE as u32)), zero, all(s.office_keeps)),
            grievance: words.grievance() * all(s.grievance_drives),
            coins,
            age,
            quarter: all(quarter as f32),
            female: L::same(words.female(), L::whole(1)),
            living_of_one: weighed.living,
            past_children: moment.tables.past_children,
        }
    }

    /// How much more satisfied they would be if their life were like this.
    #[inline(always)]
    fn gain(&self, life: Life<L>) -> L {
        self.own.foresee(life) - self.carry_on
    }

    /// The same if they moved to the place that stands at `slot` among
    /// those heard of. (They picture themselves against their neighbours here:
    /// nobody foresees that among others they would measure themselves by
    /// those. Nor do those who would leave an office count on earning more with
    /// the days it takes.)
    #[inline(always)]
    pub fn gain_of_moving(&self, slot: L::Whole, offers: &Offers) -> L {
        let (all, was) = (L::all, self.going);
        let (anew, wage, esteem) = self.work_there(slot, offers);
        let life = Life {
            well: L::look_up(&offers.well, slot),
            danger: L::look_up(&offers.danger, slot),
            wage,
            trade: esteem,
            office: all(0.0),
            held: (was.held - L::look_up(&offers.journey, slot) * self.members_going).max(all(0.0)),
            others: was.others * L::look_up(&offers.others, slot),
            living: was.living * L::look_up(&offers.living, slot),
            one_living: was.one_living * L::look_up(&offers.one_living, slot),
            one_price: L::look_up(&offers.one_price, slot),
            rested: rested(self.rests * L::look_up(&offers.rest_gives, slot), self.own.s),
            ..was
        };
        let new_trade = L::choose(anew, all(self.own.s.unknown), all(0.0));
        let unknown = all(self.own.s.unknown_place) * L::look_up(&offers.unknown, slot) + new_trade;
        let marrying = self.home_to_marry * L::look_up(&offers.homes_to_marry, slot);
        let freer = self.grievance * L::look_up(&offers.freer, slot);
        self.gain(life) + marrying + freer - self.leaving - unknown * self.caution
    }

    /// The work they would take up there: whether it is a trade new to them
    /// (`Offers::new_trade`), what they would earn, and how it is looked up to.
    #[inline(always)]
    fn work_there(&self, slot: L::Whole, offers: &Offers) -> (L::Yes, L, L) {
        let (all, was) = (L::all, self.going);
        let own = L::look_up(&offers.pay, L::or(L::shift_left::<3>(slot), self.trade)) * self.skill;
        let at = L::or(L::shift_left::<1>(slot), self.reads);
        let knows = all(1.0) + L::look_up(&offers.new_does, at) * was.schooled;
        let new = L::look_up(&offers.new_pay, at) * self.new_skill * knows;
        let anew = (own * all(self.own.s.worth_beginning)).below(new);
        (anew, L::choose(anew, new, own), L::choose(anew, L::look_up(&offers.new_esteem, at), was.trade))
    }

    /// The same if they married `other`: two purses, two earners, and their
    /// small children.
    #[inline(always)]
    pub fn gain_of_marrying(&self, other: &Match<L>) -> L {
        let (all, was, s) = (L::all, self.going, self.own.s);
        // A child is to be expected, unless she is past it.
        let zero = all(0.0);
        let hers = L::choose(self.female, self.age, other.age(self.quarter));
        let child = L::choose(hers.below(all(self.past_children)), all(1.0), zero);
        let living = was.living + other.living + child * self.living_of_a_child();
        let life = Life {
            held: (was.held + other.held - all(s.setting_up as f32)).max(zero),
            others: other.earned,
            living,
            one_living: all(1.0) / living,
            one_member: all(1.0) / (self.members_going + other.members + child),
            family: was.family
                + wants_family(self.age, s) * (all(s.married - s.alone) + child * children_add(all(1.0), s)),
            ..was
        };
        // (a year older than suits them is as bad as a year younger)
        let older = self.age - other.age(self.quarter);
        let apart = (older - L::choose(self.female, all(-4.0 * s.he_is_older), all(4.0 * s.he_is_older))).size();
        let late = (self.age - all(4.0 * s.late.0)).max(zero);
        self.gain(life) - apart * all(0.25 * s.years_apart) - late * all(0.25 * s.late.1)
    }

    /// What a newborn's living costs a quarter. It eats more as it grows: this
    /// much on average over the time they look ahead.
    #[inline(always)]
    fn living_of_a_child(&self) -> L {
        let (all, s) = (L::all, self.own.s);
        let grows = all((1.0 - s.baby_ration) * 0.125 / s.full_ration_age);
        let ration = all(s.baby_ration) + grows * self.own.ahead.min(all(4.0 * s.full_ration_age));
        ration * all(self.living_of_one)
    }

    /// The same if a child were born to them.
    #[inline(always)]
    pub fn gain_of_a_child(&self, words: &Words<L>) -> L {
        let (all, was, s) = (L::all, self.as_it_is, self.own.s);
        let living = was.living + self.living_of_a_child();
        let children = words.children();
        let life = Life {
            living,
            one_living: all(1.0) / living,
            one_member: was.one_member / (all(1.0) + was.one_member),
            family: was.family + children_add(children + all(1.0), s) - children_add(children, s),
            ..was
        };
        self.gain(life)
    }

    /// Farthings lost at once: what it costs a mother or father to pay for a
    /// child's schooling or its master.
    #[inline(always)]
    pub fn gain_of_paying(&self, cost: L) -> L {
        let was = self.as_it_is;
        self.gain(Life { held: (was.held - cost).max(L::all(0.0)), ..was })
    }

    /// The same if they robbed others this once, for so many coins: less if they
    /// are in poor health. The risk is that of losing the life ahead of them, and
    /// the cautious fear it more.
    #[inline(always)]
    pub fn gain_of_robbing(&self, brings: f32, risk: f32) -> L {
        let (all, was) = (L::all, self.as_it_is);
        let fear = all(risk) * (all(0.4) + all(1.2) * self.caution);
        let brings = all(brings) * able(self.own.sound - was.gap, self.own.s);
        self.gain(Life { held: was.held + brings, danger: was.danger + fear * self.own.one_ahead, ..was })
    }

    /// The same if they went to school for a while (a child in place of
    /// helping at home, a grown person working less), or stayed on there.
    #[inline(always)]
    fn gain_of_studying(&self, words: &Words<L>, fee: f32, weighed: &Weighed) -> L {
        let (all, was, s) = (L::all, self.as_it_is, self.own.s);
        let (zero, one) = (all(0.0), all(1.0));
        let years = words.schooling();
        let after = years + all(s.course * 0.25) * learns(self.age, s);
        // What they learn is theirs for the rest of the time they look ahead:
        // about the share of it in which goods would wear out.
        let more = (schooled(after, s) - was.schooled) * self.own.renewed;
        let does = L::look_up(&weighed.schooling_does, self.trade);
        let better = self.tireless * (self.days - self.rests) * does * more;
        let hopes = L::choose(L::same(words.reads(), L::whole(1)), zero, all(s.hope))
            * (all(weighed.learned_pay) * self.new_skill - was.wage).max(zero);
        let away = self.tireless * all(s.study_time) * (all(s.course) * self.own.one_ahead).min(one);
        let life = Life {
            held: (was.held - self.cost_of_a_course(fee)).max(zero),
            wage: (was.wage + better + hopes - L::choose(self.child, zero, away)).max(zero),
            schooled: was.schooled + more,
            ..was
        };
        self.gain(life)
    }

    /// Farthings a course at school costs: the fees, and a child's help.
    #[inline(always)]
    pub fn cost_of_a_course(&self, fee: f32) -> L {
        let (all, s) = (L::all, self.own.s);
        all(s.course) * (all(fee) + L::choose(self.child, self.helps, all(0.0)))
    }

    /// Farthings an apprenticeship costs, if the master asks for `premium`:
    /// that, and the child's help until it is grown.
    #[inline(always)]
    pub fn cost_of_a_master(&self, premium: L) -> L {
        premium + self.helps * (L::all(self.own.s.grown as f32 * 4.0) - self.age).max(L::all(0.0))
    }

    /// The same if they rested this share of their days.
    #[inline(always)]
    fn gain_of_resting(&self, rests: L) -> L {
        let was = self.as_it_is;
        let does = self.skill_a_day;
        let rested = rested(rests * L::all(self.rest_gives), self.own.s);
        self.gain(Life { wage: does * (self.days - rests), rested, ..was })
    }

    /// Notes those who are single, and what they would bring to a marriage.
    #[inline(always)]
    fn note_singles(&self, mut bits: u32, first: u32, people: &[Person], list: &mut Vec<Single>) {
        let (mut held, mut living, mut members) = ([0; MOST], [0; MOST], [0; MOST]);
        L::store_whole(self.going.held.to_whole(), &mut held);
        L::store_whole(self.going.living.to_whole(), &mut living);
        L::store_whole(self.members_going.to_whole(), &mut members);
        while bits != 0 {
            let k = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let p = &people[k];
            let (held, living, members) = (held[k] as f32, living[k] as f32, members[k] as f32);
            let row = [p.born as f32, p.earned as f32, held, living, members, 0.0, 0.0, 0.0];
            list.push(Single { number: first + k as u32, born: p.born, female: p.female, row });
        }
    }

    /// Whether it has a home to be had (or a room, for those who would come
    /// alone), and they can pay the journey.
    #[inline(always)]
    fn can_move(&self, slot: L::Whole, offers: &Offers) -> L::Yes {
        let journey = L::look_up(&offers.journey, slot);
        L::both(
            L::choose(self.members_going.below(L::all(1.5)), L::all(0.25), L::all(0.75))
                .below(L::look_up(&offers.can, slot)),
            L::not((self.coins * self.as_it_is.one_member).below(journey)),
        )
    }
}

impl Weighing<'_, f32> {
    /// The trade somebody who has `own` would take up in the place at `slot`.
    pub fn trade_there(&self, own: u8, slot: usize, offers: &Offers) -> u8 {
        let (anew, ..) = self.work_there(slot as u32, offers);
        if anew {
            offers.new_trade[slot * 2 + self.reads as usize]
        } else {
            own
        }
    }
}

/// What life offers several people, from 0 to 1, if the others at their home
/// earned `others` times what they did (see `Prospects`).
#[inline(always)]
pub(crate) fn on_offer<L: Lanes>(
    words: &Words<L>,
    home: &[L; 8],
    weighed: &Weighed,
    others: f32,
    usual: &Usual,
    moment: &Moment,
) -> L {
    let mut weighing = Weighing::of(words, home, weighed, usual, moment);
    // (Against a half all round, each part counts for just what it is.)
    weighing.own.measure.used = [L::all(0.5); 4];
    let was = weighing.as_it_is;
    weighing.own.foresee(Life { others: was.others * L::all(others), ..was })
}

/// What people know of somebody they might marry.
pub(crate) struct Match<L> {
    born: L,
    earned: L,
    /// What they would bring, with their small children: farthings held, what
    /// a quarter's living costs, and how many they are.
    held: L,
    living: L,
    members: L,
}

impl<L: Lanes> Match<L> {
    #[inline(always)]
    pub fn of([born, earned, held, living, members, ..]: [L; 8]) -> Match<L> {
        Match { born, earned, held, living, members }
    }

    fn age(&self, quarter: L) -> L {
        quarter - self.born
    }
}

#[inline(always)]
pub(crate) fn decide<L: Lanes>(place: &mut Place, conditions: &Conditions, moment: &Moment, notes: &mut Notes) {
    let (s, quarter) = (moment.settings, moment.quarter);
    let all = L::all;
    let (zero, half) = (all(0.0), all(0.5));
    let fee = conditions.healer_fee as f32;
    let weighed = notes.weighed.as_ref().expect("the place has been looked at");
    let offers = &weighed.offers;
    notes.asking_healer.clear();
    notes.asking_trade.clear();
    notes.asking_move.clear();
    notes.asking_school.clear();
    notes.staying_at_school.clear();
    notes.leaving_school.clear();
    notes.coming_of_age.clear();
    notes.singles.singles.clear();
    notes.homes.clear();
    notes.homes.extend(place.homes.iter().map(|home| weigh(home, conditions)));

    for (batch, people) in place.people.chunks_mut(L::N).enumerate() {
        let mut words = Words::<L>::of(people);
        let home = homes_of::<L>(people, &notes.homes);
        let weighing = Weighing::of(&words, &home, weighed, &place.usual, moment);
        let Weighing { as_it_is, threshold, new_skill, child, age, .. } = weighing;
        let [_, _, _, one_grown, _, coins, ..] = home;
        let ids = words.id();
        let trades = words.trade();
        let grown = L::not(child);
        let busy = words.busy();
        let free = L::same(busy, L::whole(NOTHING as u32));
        let studies = L::same(busy, L::whole(STUDYING as u32));

        // A healer. (For a child it is weighed in the same way on its behalf:
        // its traits are near its parents'.)
        let mut asks_healer = zero.below(zero);
        if conditions.healer_room > 0 {
            let seen =
                Life { gap: as_it_is.gap * all(1.0 - s.healer_mends), held: as_it_is.held - all(fee), ..as_it_is };
            let gain = weighing.gain(seen);
            let can_pay = L::not(coins.below(all(fee)));
            asks_healer = L::both(can_pay, (threshold * all(s.step_healer)).below(gain));
        }

        // Saving more or less. A purse follows all the grown people of the
        // home, so each can move it only so far.
        let so_far = all(s.keeps_step) * one_grown;
        let more = weighing.gain(Life { keeps: as_it_is.keeps + so_far, ..as_it_is });
        let less = weighing.gain(Life { keeps: as_it_is.keeps - so_far, ..as_it_is });
        let step = L::choose(less.below(more), all(s.keeps_step), all(-s.keeps_step));
        let worth_it = L::both(grown, (threshold * all(s.step_saving)).below(more.max(less)));
        let was = words.keeps();
        let keeps = L::choose(worth_it, (was + step).within(0.0, s.keeps_most), was);

        // Resting more or less, and working for so much less or more.
        let was = weighing.rests;
        let (least, most) = s.rest_within;
        let up = (was + all(s.rest_step)).within(least, most).min(weighing.days);
        let down = (was - all(s.rest_step)).within(least, most);
        let (more, less) = (weighing.gain_of_resting(up), weighing.gain_of_resting(down));
        let worth_it = L::both(grown, (threshold * all(s.step_rest)).below(more.max(less)));
        words.set_rests(L::choose(worth_it, L::choose(less.below(more), up, down), was));

        // Another trade: the best of those with an opening, as it looks today.
        // (Nobody who has just made a big change thinks of another.)
        let paused = words.practice(quarter).below(all(s.pause as f32));
        let settling_in = words.stayed(quarter).below(all(s.pause as f32));
        let ready = L::both(grown, L::both(L::not(paused), L::not(settling_in)));
        let nothing = all(-1.0);
        let (mut best, mut change) = (nothing, zero);
        let unknown = all(s.unknown) * weighing.caution;
        // (A child's parents look for a master for it, in their own trade or
        // another. In another he asks to be paid.)
        let old_enough = L::not(age.below(all((s.apprentice_from * 4) as f32)));
        let settled = L::not(settling_in);
        let has_master = L::same(busy, L::whole(APPRENTICED as u32));
        let for_a_master = L::both(L::both(child, settled), L::both(old_enough, L::not(has_master)));
        let premium = all(conditions.apprentice_fee as f32);
        let to_a_master = as_it_is.held - L::choose(child, weighing.cost_of_a_master(premium), zero);
        let to_a_parent = as_it_is.held - L::choose(child, weighing.cost_of_a_master(zero), zero);
        for t in 0..TRADES {
            if conditions.openings[t] == 0 {
                continue;
            }
            let own = L::same(trades, L::whole(t as u32));
            let knows = all(1.0) + all(weighed.schooling_does[t]) * as_it_is.schooled;
            let there = Life {
                wage: all(weighed.told_pay[t]) * new_skill * knows,
                trade: all(weighed.esteem[t]),
                held: L::choose(own, to_a_parent, to_a_master).max(zero),
                ..as_it_is
            };
            let looks = (moment.luck.draws::<L>(ids, Ask::Look, (t + (t >= SCHOOL_LOOKS) as usize) as u32) - half)
                * all(2.0 * s.chance);
            // (a child knows its parents' trade)
            let gain = weighing.gain(there) - L::choose(own, zero, unknown) + looks;
            let pays = L::either(own, L::not(coins.below(premium)));
            let mut can = L::either(L::both(ready, L::not(own)), L::both(for_a_master, pays));
            if t == FARMING {
                can = L::both(can, grown);
            }
            if t == TEACHING {
                can = L::both(can, L::same(words.reads(), L::whole(1)));
            }
            let better = L::both(can, best.below(gain));
            best = L::choose(better, gain, best);
            change = L::choose(better, all((t + 1) as f32), change);
        }

        // Another place: the one on their mind, and two or three others.
        let old_mind = words.mind();
        let old_mind = match weighed.just_heard {
            // (what was talked of there before is forgotten)
            Some(place) => L::choose((old_mind - all(place as f32)).size().below(half), zero, old_mind),
            None => old_mind,
        };
        let first_place = all(MOVES as f32);
        if offers.any {
            let which = (moment.luck.draws::<L>(ids, Ask::Weigh, 0) * all(4096.0)).to_whole();
            let on_mind = (old_mind - first_place).within(0.0, (HEARD - 1) as f32).to_whole();
            let some = L::part::<6>(which, 7);
            let has_one = L::both(L::not(old_mind.below(first_place)), old_mind.below(all(STUDY as f32)));
            let slots = [
                L::or(L::only(has_one, on_mind), L::only(L::not(has_one), some)),
                L::part::<0>(which, 7),
                L::part::<3>(which, 7),
            ];
            for (i, slot) in slots.into_iter().enumerate() {
                let looks = (moment.luck.draws::<L>(ids, Ask::Weigh, 1 + i as u32) - half) * all(2.0 * s.chance);
                let gain = weighing.gain_of_moving(slot, offers) + looks;
                let better = L::both(L::both(ready, weighing.can_move(slot, offers)), best.below(gain));
                best = L::choose(better, gain, best);
                change = L::choose(better, L::from_whole(slot) + first_place, change);
            }
        }

        // School. Those who are there stay for as long as they gain by it.
        let mut stays = zero.below(zero);
        if conditions.school_room > 0 {
            let fee = conditions.school_fee as f32;
            let gain = weighing.gain_of_studying(&words, fee, weighed);
            let can_pay = L::not(coins.below(all(fee)));
            stays = L::both(L::both(studies, can_pay), zero.below(gain));
            let old_enough = L::not(age.below(all((s.study_from * 4) as f32)));
            let can = L::either(ready, L::both(L::both(child, settled), old_enough));
            let can = L::both(L::both(can, free), can_pay);
            let looks = (moment.luck.draws::<L>(ids, Ask::Look, SCHOOL_LOOKS as u32) - half) * all(2.0 * s.chance);
            let gain = gain + looks;
            let better = L::both(can, best.below(gain));
            best = L::choose(better, gain, best);
            change = L::choose(better, all(STUDY as f32), change);
        }

        // The urge to make the change on their mind builds up while they see
        // a gain in it, and fades by itself.
        let found = nothing.below(best);
        let another = L::both(found, half.below((change - old_mind).size()));
        let left = words.urge() * all(s.urge_left);
        let left = L::choose(another, left * all(s.urge_carried), left);
        let new_urge = L::choose(found, (left + best).within(0.0, 7.9), left);
        let to_school = all(STUDY as f32 - 0.5).below(change);
        let moves = L::both(L::not(change.below(first_place)), L::not(to_school));
        let step = L::choose(moves, all(s.step_moving), L::choose(to_school, all(s.step_study), all(1.0)));
        let acts = L::both(L::both(found, zero.below(best)), (threshold * step).below(new_urge));
        words.set_urge(new_urge);
        words.set_mind_and_keeps(L::choose(found, change, old_mind), keeps);
        let spouse = words.spouse();
        words.put_back(people);

        let here = here(people);
        let first = (batch * L::N) as u32;
        let old_enough = L::not(weighing.age.below(all((s.marries_from * 4) as f32)));
        let single = L::both(L::same(spouse, L::whole(NOBODY)), old_enough);
        let single = L::bits(single) & here;
        if single != 0 {
            weighing.note_singles(single, first, people, &mut notes.singles.singles);
        }
        note(L::bits(asks_healer) & here, first, &mut notes.asking_healer);
        let for_a_trade = L::both(acts, change.below(first_place));
        note(L::bits(for_a_trade) & here, first, &mut notes.asking_trade);
        note(L::bits(L::both(acts, to_school)) & here, first, &mut notes.asking_school);
        note(L::bits(stays) & here, first, &mut notes.staying_at_school);
        note(L::bits(L::both(studies, L::not(stays))) & here, first, &mut notes.leaving_school);
        let last_quarter = L::both(child, all((s.grown * 4) as f32 - 1.5).below(age));
        note(L::bits(last_quarter) & here, first, &mut notes.coming_of_age);
        note(L::bits(L::both(acts, moves)) & here, first, &mut notes.asking_move);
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
