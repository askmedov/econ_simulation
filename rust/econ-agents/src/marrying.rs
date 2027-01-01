//! Marrying. Those who are single look around in their place, wish for it more
//! or less, and in the end ask somebody; if the other is of the same mind and
//! there is a home for them, they marry.
//!
//! Only the single are gone over here, gathered together (`decide` notes who
//! they are), so that nobody else is held up by it.

use crate::conditions::{Answer, Conditions};
use crate::decide::{Match, Weighing};
use crate::finding::AtHome;
use crate::lanes::{Lanes, MOST};
use crate::life::{homes_of, HomeRow, Moment, Notes};
use crate::luck::Ask;
use crate::person::{Person, Words, NOBODY, URGE};
use crate::place::{Home, Place, MOST_HOMES};

/// Somebody single, and what they would bring to a marriage.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Single {
    /// Their number in the place.
    pub number: u32,
    pub born: i16,
    pub female: bool,
    /// As `Match::of` reads it.
    pub row: HomeRow,
}

impl Single {
    /// Farthings a quarter's living costs them and their small children.
    fn living(&self) -> f32 {
        self.row[3]
    }
}

/// Lists used while a place's single people look around.
#[derive(Default)]
pub(crate) struct Lists {
    /// As `decide` finds them, then the men and the women, oldest first.
    pub singles: Vec<Single>,
    sides: [Vec<Single>; 2],
    /// When each was born and where they stand in `singles`, to sort by.
    order: Vec<u64>,
    /// Who asks whom: their turn, and their numbers among the singles of
    /// their side.
    proposals: Vec<Proposal>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Proposal {
    turn: u32,
    /// Whether a woman asks.
    side: u8,
    asks: u32,
    asked: u32,
}

/// How many people one looks at in a quarter.
const LOOKS_AT: usize = 3;

/// The single look around, among those of about their age, and those who have
/// made up their mind propose.
#[inline(always)]
pub(crate) fn look_around<L: Lanes>(place: &mut Place, moment: &Moment, notes: &mut Notes) {
    let (s, luck) = (moment.settings, &moment.luck);
    let all = L::all;
    let Lists { singles, sides, order, proposals } = &mut notes.singles;
    let weighed = notes.weighed.as_ref().expect("the place has been looked at");
    proposals.clear();
    for (side, female) in sides.iter_mut().zip([false, true]) {
        order.clear();
        let of_side = singles.iter().enumerate().filter(|(_, x)| x.female == female);
        order.extend(of_side.map(|(i, x)| ((x.born as i32 - i16::MIN as i32) as u64) << 32 | i as u64));
        order.sort_unstable();
        side.clear();
        side.extend(order.iter().map(|&at| singles[at as u32 as usize]));
    }
    if sides.iter().any(|side| side.is_empty()) {
        return;
    }
    for (side, own) in sides.iter().enumerate() {
        let others = &sides[1 - side];
        // Men look for somebody a little younger, women a little older.
        let older = (s.he_is_older * 4.0) as i32 * if side == 0 { 1 } else { -1 };
        let mut near = 0;
        for (batch, group) in own.chunks(L::N).enumerate() {
            let mut people = [Person::default(); MOST];
            let mut looks_at = [[0; MOST]; LOOKS_AT];
            for (k, single) in group.iter().enumerate() {
                let p = place.people[single.number as usize];
                people[k] = p;
                while near < others.len() && (others[near].born as i32) < p.born as i32 + older {
                    near += 1;
                }
                // (one draw, cut in three)
                let draw = (luck.draw(p.id, Ask::Meet, 0) * (1 << 24) as f32) as u32;
                for (i, looks_at) in looks_at.iter_mut().enumerate() {
                    let by = ((draw >> (8 * i)) & 0xFF) as usize * s.circle / 256;
                    let at = (near + by).saturating_sub(s.circle / 2).min(others.len() - 1);
                    looks_at[k] = at as u32;
                }
            }
            let people = &people[..group.len()];
            let words = Words::<L>::of(people);
            let home = homes_of::<L>(people, &notes.homes);
            let weighing = Weighing::of(&words, &home, weighed, &place.usual, moment);
            let half = all(0.5);
            let (mut best, mut whom) = (all(-1.0), all(0.0));
            for (i, looks_at) in looks_at.iter().enumerate() {
                // (where the group is short, no one looks at the first)
                let row = |k: usize| &others[looks_at[k] as usize].row;
                let other = Match::of(L::turn_round_shares(std::array::from_fn(row)));
                let liking = (luck.draws::<L>(words.id(), Ask::Likes, i as u32) - half) * all(2.0 * s.liking);
                let gain = weighing.gain_of_marrying(&other) + liking;
                let better = best.below(gain);
                best = L::choose(better, gain, best);
                whom = L::choose(better, all(i as f32), whom);
            }
            // The wish grows and fades as the urge to a big change does.
            let zero = all(0.0);
            let wish = (words.wish() * all(s.urge_left) + best).within(0.0, 7.9);
            let asks = L::both(zero.below(best), (weighing.threshold * all(s.step_marrying)).below(wish));

            let (mut wishes, mut whoms) = ([0; MOST], [0; MOST]);
            L::store_whole((wish * all(URGE)).to_whole(), &mut wishes);
            L::store_whole(whom.to_whole(), &mut whoms);
            let asks = L::bits(asks);
            for (k, single) in group.iter().enumerate() {
                place.people[single.number as usize].wish = wishes[k] as u16;
                if asks >> k & 1 == 1 {
                    let turn = (luck.draw(people[k].id, Ask::Turn, 2) * (1 << 24) as f32) as u32;
                    let asked = looks_at[whoms[k] as usize][k];
                    // (a sister or brother is no match, however well liked)
                    if close_kin(&people[k], &place.people[others[asked as usize].number as usize]) {
                        continue;
                    }
                    proposals.push(Proposal { turn, side: side as u8, asks: (batch * L::N + k) as u32, asked });
                }
            }
        }
    }
}

/// Parent and child, or with a parent in common.
fn close_kin(a: &Person, b: &Person) -> bool {
    let same = |x: u32, y: u32| x != NOBODY && x == y;
    same(a.mother, b.mother)
        || same(a.father, b.father)
        || [a.mother, a.father].contains(&b.id)
        || [b.mother, b.father].contains(&a.id)
}

/// Those who were asked answer, one after another as luck has it, and those
/// who agree marry if they have where to live.
pub(crate) fn weddings(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
) {
    let s = moment.settings;
    let Lists { sides, proposals, .. } = &mut notes.singles;
    let weighed = notes.weighed.as_ref().expect("the place has been looked at");
    proposals.sort_unstable();
    // (Every home before this one is lived in.)
    let mut lived_in = 0;
    let mut homeless = 0;
    for proposal in proposals.iter() {
        let side = proposal.side as usize;
        let (asks, asked) = (&sides[side][proposal.asks as usize], &sides[1 - side][proposal.asked as usize]);
        let numbers = [asks.number as usize, asked.number as usize];
        let [a, b] = numbers.map(|n| place.people[n]);
        if a.spouse != NOBODY || b.spouse != NOBODY {
            continue;
        }
        let words = Words::<f32>::of(std::slice::from_ref(&b));
        let weighing = Weighing::of(&words, &notes.homes[b.home as usize], weighed, &place.usual, moment);
        let liking =
            (moment.luck.draw(b.id ^ a.id.rotate_left(16), Ask::Likes, LOOKS_AT as u32) - 0.5) * 2.0 * s.liking;
        let gain = weighing.gain_of_marrying(&Match::of(asks.row)) + liking;
        if gain <= 0.0 || b.wish as f32 / URGE + gain < weighing.threshold * s.step_marrying {
            let wish = &mut place.people[numbers[0]].wish;
            *wish = (*wish as f32 * s.urge_carried) as u16;
            answer.turned_down += 1;
            continue;
        }

        // Whoever has a home of their own takes the other in: the man, if both
        // have. Or else they set one up.
        let [man, woman] = if side == 0 { [a, b] } else { [b, a] };
        let own_home = |p: &Person| place.homes[p.home as usize].grown == 1 && !place.homes[p.home as usize].lodges;
        let share_one = man.home == woman.home && place.homes[man.home as usize].grown == 2;
        let home = if own_home(&man) || share_one { Some(man.home) } else { own_home(&woman).then_some(woman.home) };
        let home = match home {
            Some(home) => home,
            None => {
                let brings = |p: &Person| {
                    let home = &place.homes[p.home as usize];
                    home.coins / home.members.max(1) as i64
                };
                let room = answer.new_homes < conditions.homes;
                // (and food and firewood to begin with)
                let living = asks.living() + asked.living();
                let needs = s.setting_up + (living * s.start_with) as i64;
                let can_pay = brings(&man) + brings(&woman) >= needs;
                if !room || !can_pay {
                    homeless += (!room && can_pay) as u32;
                    answer.no_home_to_marry += 1;
                    continue;
                }
                while place.homes.get(lived_in).is_some_and(|home| home.members > 0) {
                    lived_in += 1;
                }
                let empty = (lived_in < place.homes.len()).then_some(lived_in);
                if empty.is_none() && place.homes.len() == MOST_HOMES {
                    continue;
                }
                answer.new_homes += 1;
                empty.map_or_else(|| place.add_home(Home::default()), |home| home as u16)
            }
        };
        let new = place.homes[home as usize].members == 0;
        for number in numbers {
            let from = place.people[number].home as usize;
            move_in(place, number, home, &mut notes.at_home, moment);
            if place.homes[from].members == 0 {
                lived_in = lived_in.min(from);
            }
        }
        place.homes[home as usize].lodges = false;
        if new {
            place.homes[home as usize].coins -= s.setting_up;
            answer.setting_up += s.setting_up;
        }
        for (number, spouse) in [(numbers[0], b.id), (numbers[1], a.id)] {
            let p = &mut place.people[number];
            (p.spouse, p.wish, p.mind, p.urge) = (spouse, 0, 0, 0);
        }
        place.wives += 1;
        answer.weddings += 1;
    }
    if homeless + answer.new_homes > 0 {
        place.short_of_homes = homeless as f32 / (homeless + answer.new_homes) as f32;
    }
}

/// Somebody moves to another home of the place with their small children, and
/// their share of what the one they leave holds. If they were the only grown
/// person there, everybody comes.
fn move_in(place: &mut Place, number: usize, to: u16, at_home: &mut AtHome, moment: &Moment) {
    let p = place.people[number];
    let from = p.home;
    if from == to {
        return;
    }
    let home = place.homes[from as usize];
    let from_age = moment.settings.grown * 4;
    let everybody = home.grown == 1;
    let goes = |&other: &usize| {
        let q = &place.people[other];
        let theirs = q.age(moment.quarter) < from_age && (q.mother == p.id || q.father == p.id);
        other == number || everybody || theirs
    };
    let go: Vec<usize> = at_home.of(from).filter(goes).collect();
    let moved = go.len() as i64;
    for other in go {
        place.people[other].home = to;
        at_home.moves(other, from, to);
    }
    let share = |x: i64| x * moved / home.members as i64;
    let (coins, food, goods) = (share(home.coins), share(home.food as i64) as u32, share(home.goods as i64) as u32);
    let left = &mut place.homes[from as usize];
    left.members -= moved as u16;
    left.grown -= 1;
    (left.coins, left.food, left.goods) = (left.coins - coins, left.food - food, left.goods - goods);
    let joined = &mut place.homes[to as usize];
    joined.members += moved as u16;
    joined.grown += 1;
    (joined.coins, joined.food, joined.goods) = (joined.coins + coins, joined.food + food, joined.goods + goods);
}
