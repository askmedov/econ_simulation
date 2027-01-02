//! Who has a say in a place, and how much of it.
//!
//! Nothing stores what kind of government a place has. Everybody grown has a
//! say, some more than others, from five sources, each as strong as what stands
//! behind it. "Democracy" and "dictatorship" are names for how it is spread.

use crate::settings::Governing;
use econ_agents::person::{GUARD, NO_OFFICE};
use econ_agents::{Home, Person, Place};

/// Where a say comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Everybody has the same.
    Heads,
    Wealth,
    Learning,
    /// Having sat on the council, or being a child of somebody who did.
    Family,
    /// The guards, for whoever commands them.
    Force,
}

pub const SOURCES: usize = 5;

/// How much each source counts: all 1 is as it comes, one raised leans toward
/// it, and only one above 0 holds it for good.
pub type Weights = [f32; SOURCES];

impl Source {
    pub const ALL: [Source; SOURCES] = [Source::Heads, Source::Wealth, Source::Learning, Source::Family, Source::Force];

    pub fn name(self) -> &'static str {
        ["heads", "wealth", "learning", "family", "force"][self as usize]
    }

    /// Nothing but this one counts.
    pub fn alone(self) -> Weights {
        std::array::from_fn(|source| (source == self as usize) as u32 as f32)
    }
}

/// What we call it, by who holds half of all the say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rule {
    /// Many.
    #[default]
    Democracy,
    /// A few, mostly as the families they are.
    Aristocracy,
    /// A few, mostly by what they own.
    Merchants,
    /// A few, mostly by what they have learned.
    Scholars,
    /// One, mostly as the family they are.
    Lordship,
    /// One, mostly by force.
    Dictatorship,
}

pub const RULES: usize = 6;

impl Rule {
    pub const ALL: [Rule; RULES] =
        [Rule::Democracy, Rule::Aristocracy, Rule::Merchants, Rule::Scholars, Rule::Lordship, Rule::Dictatorship];

    pub fn name(self) -> &'static str {
        ["democracy", "aristocracy", "merchants", "scholars", "lordship", "dictatorship"][self as usize]
    }

    /// The weights that hold a place to it, for the names that stand for some.
    pub fn held(self) -> Option<Weights> {
        match self {
            Rule::Democracy => Some(Source::Heads.alone()),
            Rule::Aristocracy => Some(Source::Family.alone()),
            Rule::Merchants => Some(Source::Wealth.alone()),
            Rule::Scholars => Some(Source::Learning.alone()),
            Rule::Lordship => None,
            Rule::Dictatorship => Some(Source::Force.alone()),
        }
    }
}

/// Everybody's say in a place. (The lists go by the grown, in the order they
/// stand among its people.)
#[derive(Debug, Default)]
pub struct Say {
    /// Where they stand among the place's people.
    pub numbers: Vec<u32>,
    /// Their part of all the say there is.
    pub say: Vec<f32>,
    /// How strong each source is.
    pub strength: [f32; SOURCES],
    /// The numbers of those who hold an office, and how many of them are guards.
    pub officials: Vec<u32>,
    pub guards: u32,
    /// Those who may think of sitting, by where they stand in these lists, and
    /// how much they would like to.
    pub(crate) may_sit: Vec<(f32, u32)>,
    /// What it is called.
    pub rule: Rule,
}

/// What the council remembers that a say hangs on.
pub(crate) struct Remembered<'a> {
    /// Years sat, by whoever sat, in order of their numbers; it fades.
    pub sat: &'a [(u32, f32)],
    /// What buildings, or parts of them, are worth to whoever has them.
    pub property: &'a [(u32, f32)],
    pub captain: u32,
    /// Whether somebody rules alone.
    pub ruled: bool,
    /// 1 when people have just risen, and less as it is forgotten.
    pub risen: f32,
    pub weights: Weights,
}

impl Say {
    pub(crate) fn of(place: &Place, quarter: i32, grown_from: i32, past: &Remembered, s: &Governing) -> Say {
        let (sat, property) = (Listed::new(past.sat), Listed::new(past.property));
        // (Only the grown are kept: each is written over whoever came before
        // and wasn't.)
        let is_grown = |p: &Person| p.age(quarter) >= grown_from;
        // (Counting them first costs nothing: it fetches everybody from memory
        // in one go, which is most of the work.)
        let most = place.people.iter().filter(|p| is_grown(p)).count() + 1;
        let mut all = vec![Has::default(); most];
        let (mut may_sit, mut n_may) = (vec![(0.0, 0); most], 0);
        let (mut officials, mut guards, mut captain, mut n) = (Vec::new(), 0, None, 0);
        let owns = |home: &Home| home.coins.max(0) as f32 + home.goods as f32 * s.goods_worth;
        let owned: Vec<f32> = place.homes.iter().map(|home| owns(home) / home.grown.max(1) as f32).collect();
        for (number, p) in place.people.iter().enumerate() {
            all[n] = Has {
                number: number as u32,
                wealth: owned[p.home as usize] + if property.may_have(p.id) { property.of(p.id) } else { 0.0 },
                learning: p.schooling as f32,
                family: sat.of_family(p, s.from_parents),
            };
            if p.office != NO_OFFICE {
                officials.push(number as u32);
                guards += (p.office == GUARD) as u32;
                captain = captain.or((p.id == past.captain).then_some(n));
            }
            // (Most would rather not sit, whatever the day. All of it is looked
            // at together, since nobody could guess the answers one by one.)
            let wants = (p.ambition as i32 + p.attachment as i32) as f32 * (1.0 / 255.0) - s.would_rather_not;
            may_sit[n_may] = (wants, n as u32);
            n_may += (may_sit_by_now(p, quarter, s) & (wants > 0.0)) as usize;
            n += is_grown(p) as usize;
        }
        all.truncate(n);
        may_sit.truncate(n_may);
        let n = n.max(1) as f32;
        let (mut coins, mut lessons, mut years) = (0.0, 0.0, 0.0);
        all.iter().for_each(|x| (coins, lessons, years) = (coins + x.wealth, lessons + x.learning, years + x.family));
        let mut rich = 0.0;
        if past.weights[Source::Wealth as usize] > 0.0 && coins > 0.0 {
            let mut owned = Spread::default();
            let share = 1.0 / coins;
            all.iter().for_each(|x| owned.add(x.wealth * n * share, x.wealth * share));
            rich = owned.held_by(n / 10.0);
        }
        let meet = (s.can_meet / n).min(1.0).powf(0.3) * if past.ruled { s.meets_if_ruled } else { s.meets };
        let by_itself = [
            meet + past.risen,
            rich,
            s.writes * (1.0 + n / 25.0).log2(),
            s.families * years / (years + s.families_from),
            if captain.is_some() { (s.armed * guards as f32 / n).min(s.armed_most) } else { 0.0 },
        ];
        let mut strength: [f32; SOURCES] = std::array::from_fn(|k| by_itself[k] * past.weights[k]);
        // (Where nothing that counts is there, nobody has more to say than
        // anybody else.)
        for (source, all) in [(Source::Wealth, coins), (Source::Learning, lessons)] {
            strength[source as usize] *= (all > 0.0) as u32 as f32;
        }
        if strength.iter().sum::<f32>() <= 0.0 {
            strength[Source::Heads as usize] = 1.0;
        }
        let whole: f32 = strength.iter().sum();
        let part = |source: Source, sum: f32| strength[source as usize] / (whole * sum.max(1e-6));
        let (head, coin) = (part(Source::Heads, n), part(Source::Wealth, coins));
        let (lesson, year) = (part(Source::Learning, lessons), part(Source::Family, years));
        let force = part(Source::Force, 1.0);
        let of = |x: &Has| head + coin * x.wealth + lesson * x.learning + year * x.family;
        let mut say: Vec<f32> = all.iter().map(of).collect();
        if let Some(captain) = captain.and_then(|at| say.get_mut(at)) {
            *captain += force;
        }

        let mut spread = Spread::default();
        say.iter().for_each(|&say| spread.add(say * n, say));
        let (holders, least) = spread.half();
        let most = say.iter().position(|&say| say >= 0.5);
        let rule = match most {
            Some(at) if force > year * all[at].family => Rule::Dictatorship,
            Some(_) => Rule::Lordship,
            None if holders >= s.few * n + 2.0 => Rule::Democracy,
            None => {
                let theirs = all.iter().zip(&say).filter(|(_, say)| **say * n >= least);
                let [family, wealth, learning] = theirs.fold([0.0; 3], |sum, (x, _)| {
                    [sum[0] + year * x.family, sum[1] + coin * x.wealth, sum[2] + lesson * x.learning]
                });
                match () {
                    () if family >= wealth.max(learning) => Rule::Aristocracy,
                    () if wealth >= learning => Rule::Merchants,
                    () => Rule::Scholars,
                }
            }
        };
        // (Nobody with a fifth of the say is left out.)
        let great = |&at: &usize| {
            let p = &place.people[all[at].number as usize];
            say[at] > s.cannot_be_left_out && may_sit_by_now(p, quarter, s)
        };
        let great: Vec<u32> = (0..say.len()).filter(great).map(|at| at as u32).collect();
        may_sit.retain(|x| !great.contains(&x.1));
        may_sit.extend(great.iter().map(|&at| (1.0, at)));
        let numbers = all.iter().map(|x| x.number).collect();
        Say { numbers, say, strength, officials, guards, may_sit, rule }
    }
}

/// Whether somebody is old enough to sit, and has lived here long enough.
#[inline(always)]
fn may_sit_by_now(p: &Person, quarter: i32, s: &Governing) -> bool {
    (p.age(quarter) >= s.sits_from * 4) & (quarter - p.came as i32 >= s.sits_after)
}

/// What somebody grown has that may give them a say.
#[derive(Clone, Copy, Default)]
struct Has {
    number: u32,
    wealth: f32,
    learning: f32,
    family: f32,
}

/// Something a few people have, to be found by their number: years sat, or
/// property. Most have none, nor did their parents, and are told apart at a
/// glance.
struct Listed<'a> {
    list: &'a [(u32, f32)],
    marks: [u64; 64],
}

impl Listed<'_> {
    fn new(list: &[(u32, f32)]) -> Listed<'_> {
        let mut marks = [0; 64];
        list.iter().for_each(|(id, _)| marks[(id >> 6) as usize % 64] |= 1 << (id % 64));
        Listed { list, marks }
    }

    #[inline(always)]
    fn may_have(&self, id: u32) -> bool {
        self.marks[(id >> 6) as usize % 64] >> (id % 64) & 1 != 0
    }

    /// Somebody's own years, and a share of whichever parent's were more.
    #[inline(always)]
    fn of_family(&self, p: &Person, from_parents: f32) -> f32 {
        if !(self.may_have(p.id) | self.may_have(p.mother) | self.may_have(p.father)) {
            return 0.0;
        }
        self.of(p.id) + from_parents * self.of(p.mother).max(self.of(p.father))
    }

    fn of(&self, id: u32) -> f32 {
        self.list.binary_search_by_key(&id, |x| x.0).map_or(0.0, |at| self.list[at].1)
    }
}

/// How something is spread among people, without putting them all in order:
/// they are counted by how much they have, in steps of a fifth or so.
struct Spread {
    /// How many, and what share they have together.
    steps: [(f32, f32); STEPS],
}

const STEPS: usize = 96;
const BEGINS: i32 = (127 - 6) << 2;

impl Default for Spread {
    fn default() -> Spread {
        Spread { steps: [(0.0, 0.0); STEPS] }
    }
}

impl Spread {
    /// Somebody has `times` the average, which is the share `share` of all.
    #[inline(always)]
    fn add(&mut self, times: f32, share: f32) {
        // (A number's first bits say how often it doubles, and the next two
        // split each doubling into four. The steps begin at a 64th.)
        let step = ((times.max(0.0).to_bits() >> 21) as i32 - BEGINS).clamp(0, STEPS as i32 - 1) as usize;
        let (count, sum) = &mut self.steps[step];
        *count += 1.0;
        *sum += share;
    }

    /// How many of those who have most it takes to hold half of it all, and
    /// about how many times the average each of them has at least.
    fn half(&self) -> (f32, f32) {
        let half = 0.5 * self.steps.iter().map(|x| x.1).sum::<f32>();
        let (mut held, mut holders) = (0.0, 0.0);
        for (step, &(count, sum)) in self.steps.iter().enumerate().rev().filter(|(_, x)| x.0 > 0.0) {
            let share = ((half - held) / sum.max(1e-12)).min(1.0);
            held += sum * share;
            holders += (count * share).ceil();
            if held >= half * 0.9999 {
                return (holders, f32::from_bits(((step as i32 + BEGINS) as u32) << 21));
            }
        }
        (holders, 0.0)
    }

    /// What the `n` who have most hold together.
    fn held_by(&self, n: f32) -> f32 {
        let (mut held, mut left) = (0.0, n);
        for &(count, sum) in self.steps.iter().rev().filter(|x| x.0 > 0.0) {
            held += sum * (left / count).min(1.0);
            left -= count;
            if left <= 0.0 {
                break;
            }
        }
        held
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;
    use econ_agents::founding::Founding;
    use econ_agents::person::CAPTAIN;
    use econ_agents::{Conditions, Country};

    /// A village, and who sat in it how long.
    fn village() -> Place {
        let founding = Founding { village: (500, 600), ..Founding::default() };
        let country = Country::found(600, &founding, Default::default(), &Conditions::default(), 1, 1);
        country.places.into_iter().max_by_key(|p| p.people.len()).unwrap()
    }

    fn say(place: &Place, sat: &[(u32, f32)], captain: u32, weights: Weights) -> Say {
        let past = Remembered { sat, property: &[], captain, ruled: false, risen: 0.0, weights };
        Say::of(place, 0, 56, &past, &Settings::default().governing)
    }

    fn grown(place: &Place) -> Vec<usize> {
        (0..place.people.len()).filter(|&i| place.people[i].age(0) >= 56).collect()
    }

    #[test]
    fn all_the_say_there_is_adds_up_to_one_whatever_it_comes_from() {
        let mut place = village();
        let grown = grown(&place);
        grown[10..20].iter().for_each(|&i| place.people[i].office = GUARD);
        place.people[grown[0]].office = CAPTAIN;
        let captain = place.people[grown[0]].id;
        let mut sat: Vec<(u32, f32)> = grown[30..35].iter().map(|&i| (place.people[i].id, 9.0)).collect();
        sat.sort_by_key(|x| x.0);
        for weights in Source::ALL.map(Source::alone).into_iter().chain([[1.0; SOURCES], [1.0, 0.0, 3.0, 1.0, 0.5]]) {
            let say = say(&place, &sat, captain, weights);
            assert_eq!(say.numbers.len(), grown.len());
            let all: f32 = say.say.iter().sum();
            assert!((all - 1.0).abs() < 1e-3, "{all} under {weights:?}");
        }
    }

    #[test]
    fn what_a_place_is_called_follows_from_who_holds_half_of_the_say() {
        let mut place = village();
        let grown = grown(&place);
        let called =
            |place: &Place, sat: &[(u32, f32)], weights| say(place, sat, place.people[grown[0]].id, weights).rule;
        assert_eq!(called(&place, &[], [1.0; SOURCES]), Rule::Democracy);
        assert_eq!(called(&place, &[], Source::Force.alone()), Rule::Democracy, "nobody is armed yet");
        // Five who have sat for long, or one.
        let mut sat: Vec<(u32, f32)> = grown[30..35].iter().map(|&i| (place.people[i].id, 30.0)).collect();
        sat.sort_by_key(|x| x.0);
        assert_eq!(called(&place, &sat, Source::Family.alone()), Rule::Aristocracy);
        assert_eq!(called(&place, &sat, Source::Heads.alone()), Rule::Democracy);
        assert_eq!(called(&place, &sat[..1], Source::Family.alone()), Rule::Lordship);
        // One home owns most of what there is.
        let richest = place.people[grown[3]].home as usize;
        place.homes[richest].coins = 10_000_000;
        assert_eq!(
            called(&place, &[], [0.5, 9.0, 1.0, 1.0, 1.0]),
            if place.homes[richest].grown > 1 { Rule::Merchants } else { Rule::Lordship }
        );
        // And somebody has armed men.
        grown[40..60].iter().for_each(|&i| place.people[i].office = GUARD);
        place.people[grown[0]].office = CAPTAIN;
        let place_as_before = village();
        place.homes = place_as_before.homes;
        assert_eq!(called(&place, &[], [1.0; SOURCES]), Rule::Dictatorship);
    }

    #[test]
    fn half_is_found_without_putting_people_in_order() {
        let mut spread = Spread::default();
        let has: Vec<f32> = (1..=1000).map(|i| 1.0 / i as f32).collect();
        let all: f32 = has.iter().sum();
        has.iter().for_each(|x| spread.add(x * 1000.0 / all, x / all));
        let count = |share: f32| {
            let mut held = 0.0;
            has.iter()
                .take_while(|&&x| {
                    held += x / all;
                    held - x / all < share
                })
                .count() as f32
        };
        let (holders, _) = spread.half();
        assert!((holders - count(0.5)).abs() <= 4.0, "{holders} hold half, and {} do", count(0.5));
        let (held, exact) = (spread.held_by(100.0), has[..100].iter().sum::<f32>() / all);
        assert!((held - exact).abs() < 0.01, "a tenth hold {held}, and {exact}");
    }
}
