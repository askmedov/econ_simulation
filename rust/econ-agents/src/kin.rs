//! Births and deaths carried out, and what they mean to those who are left:
//! grief, widowhood, inheriting, orphans taken in.

use crate::conditions::{Answer, Conditions, LeftOffice};
use crate::decide::{weigh, Weighing};
use crate::finding::{AtHome, Named};
use crate::life::{Moment, Notes};
use crate::luck::Ask;
use crate::person::{Person, Words, APPRENTICED, COARSE, FINE, NOBODY, NO_OFFICE};
use crate::place::Place;
use crate::settings::{Settings, OLDEST};
use crate::totals::Totals;

/// Lists used while seeing to a place's dead.
#[derive(Default)]
pub(crate) struct Lists {
    dead: Vec<Dead>,
    /// (home of the dead, home of a child of theirs)
    heirs: Vec<(u16, u16)>,
    pub named: Named,
    fathers: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Dead {
    id: u32,
    mother: u32,
    father: u32,
    home: u16,
    child: bool,
}

/// The children born this quarter, to those `live` found might have one.
///
/// Children come unless the couple hold back. Each of the two weighs another
/// child, and holds back if it would leave them worse off by enough to act
/// on; it takes only one, and works most of the time.
pub(crate) fn births(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
) {
    let s = moment.settings;
    let weighed = notes.weighed.as_ref().expect("the place has been looked at");
    // Where the fathers are, by the order of the mothers.
    let Lists { named, fathers, .. } = &mut notes.kin;
    let husbands = notes.mothers.iter().map(|&number| place.people[number as usize].spouse);
    named.fill(husbands.enumerate().map(|(i, id)| (id, i as u32)));
    fathers.clear();
    fathers.resize(notes.mothers.len(), u32::MAX);
    for (number, p) in place.people.iter().enumerate().filter(|_| !notes.mothers.is_empty()) {
        named.noted(p.id).for_each(|i| fathers[i] = number as u32);
    }
    for (&number, &father) in notes.mothers.iter().zip(&*fathers) {
        let mother = place.people[number as usize];
        let father = (father != u32::MAX).then_some(father as usize);
        let home = weigh(&place.homes[mother.home as usize], conditions);
        let holds_back = |p: &Person| {
            let words = Words::<f32>::of(std::slice::from_ref(p));
            let weighing = Weighing::of(&words, &home, weighed, &place.usual, moment);
            weighing.gain_of_a_child(&words) < -weighing.threshold * s.step_child
        };
        if holds_back(&mother) || father.is_some_and(|father| holds_back(&place.people[father])) {
            answer.held_back += 1;
            if moment.luck.draw(mother.id, Ask::Birth, 1) < s.holding_back_works {
                continue;
            }
        }
        let id = place.ids.next().expect("enough numbers were set aside for the newborn");
        let mother = &mut place.people[number as usize];
        mother.children = mother.children.saturating_add(1);
        let mother = *mother;
        let father = father.map(|father| {
            let p = &mut place.people[father];
            p.children = p.children.saturating_add(1);
            *p
        });
        let father = father.unwrap_or(mother);
        let female = moment.luck.draw(id, Ask::Sex, 0) < 0.5;
        let mut child = Person {
            id,
            mother: mother.id,
            father: mother.spouse,
            // (as the next quarter begins, so that its first year is four
            // quarters lived, like any other)
            born: (moment.quarter + 1) as i16,
            since: (moment.quarter + 1 + s.grown * 4) as i16,
            home: mother.home,
            health: (0.95 * FINE) as u16,
            used_security: mother.used_security,
            used_family: mother.used_family,
            used_standing: mother.used_standing,
            // (where it will help; and it will have the best chance of being
            // apprenticed in it)
            trade: if female { mother.trade } else { father.trade },
            keeps: mother.keeps,
            used_rest: mother.used_rest,
            rests: (s.usual_rest * COARSE + 0.5) as u8,
            came: (moment.quarter + 1) as i16,
            female,
            ..Person::default()
        };
        let draw = |t: usize| moment.luck.draw(id, Ask::Traits, t as u32);
        child.set_traits(std::array::from_fn(|t| trait_of(mother.traits()[t], father.traits()[t], draw(t), s)));
        let home = &mut place.homes[mother.home as usize];
        home.members += 1;
        place.add_person(child);
        answer.births += 1;
    }
}

/// A child's trait: near the middle of its parents', by luck.
fn trait_of(hers: u8, his: u8, draw: f32, s: &Settings) -> u8 {
    let middle = (hers as f32 + his as f32) / 2.0;
    (middle + (draw * 2.0 - 1.0) * s.traits_differ * COARSE + 0.5).clamp(0.0, COARSE) as u8
}

/// Those who died this quarter are mourned, inherited from and taken away,
/// and children left alone are taken in.
pub(crate) fn deaths(place: &mut Place, moment: &Moment, notes: &mut Notes, answer: &mut Answer, totals: &mut Totals) {
    let dying = &notes.dying;
    answer.deaths = dying.len() as u32;
    if dying.is_empty() {
        notes.at_home.fill(&place.people, place.homes.len());
        return;
    }
    let from = moment.settings.grown * 4;
    let Lists { dead, heirs, named, .. } = &mut notes.kin;
    dead.clear();
    heirs.clear();
    for &number in dying {
        let p = &place.people[number as usize];
        let child = p.age(moment.quarter) < from;
        totals.deaths_by_age[(p.years(moment.quarter) as usize).min(OLDEST)] += 1;
        dead.push(Dead { id: p.id, mother: p.mother, father: p.father, home: p.home, child });
        if p.office != NO_OFFICE {
            answer.left_office.push(LeftOffice { person: *p, died: true });
        }
        let home = &mut place.homes[p.home as usize];
        home.members -= 1;
        home.grown -= !child as u16;
        home.earned -= p.earned as u32;
        place.workers[p.trade as usize] -= !child as u32;
        place.apprentices[p.trade as usize] -= (child && p.busy == APPRENTICED) as u32;
    }

    // Taken away: the last in the list takes the room of each. (From the
    // back, so that the numbers still to come stay right.)
    for &number in dying.iter().rev() {
        place.people.swap_remove(number as usize);
    }

    let mourns = |p: &mut Person, apart: bool| {
        let grief = if apart { moment.settings.grief_apart } else { 1.0 };
        p.grief = p.grief.max((grief * COARSE) as u8);
    };
    // Under each number, the dead who went by it, and those who left a mother
    // or father who does.
    named.fill_with_kin(dead.iter().map(|d| [d.id, d.mother, d.father]));
    for p in &mut place.people {
        // (most people have lost nobody)
        if !named.may_have_any([p.id, p.spouse, p.mother, p.father]) {
            continue;
        }
        for d in named.noted(p.id).map(|i| &dead[i]) {
            p.children = p.children.saturating_sub(1);
            mourns(p, !d.child);
        }
        let died = |id: u32| named.noted(id).map(|i| dead[i]).find(|d| d.id == id);
        if died(p.spouse).is_some() {
            p.spouse = NOBODY;
            mourns(p, false);
        }
        for parent in [p.mother, p.father] {
            if let Some(d) = died(parent) {
                mourns(p, p.age(moment.quarter) >= from);
                heirs.push((d.home, p.home));
            }
        }
    }

    // (All is passed on before anybody moves, so that nothing comes to a home
    // its people have just left.)
    for d in dead.iter() {
        if place.homes[d.home as usize].members == 0 {
            pass_on(place, d.home, heirs, answer);
        }
    }
    notes.at_home.fill(&place.people, place.homes.len());
    for d in dead.iter() {
        let left = &place.homes[d.home as usize];
        if left.members > 0 && left.grown == 0 {
            take_in(place, d.home, &mut notes.at_home, moment);
        }
    }
}

/// An emptied home's coins, food and goods go to the children of its dead who live
/// in the place, each an equal share. With none, they are nobody's here: they
/// go out of the agents' hands (to a lord, around 1300).
fn pass_on(place: &mut Place, home: u16, heirs: &[(u16, u16)], answer: &mut Answer) {
    let left = &mut place.homes[home as usize];
    let (coins, food) = (std::mem::take(&mut left.coins), std::mem::take(&mut left.food));
    let goods = std::mem::take(&mut left.goods);
    let to: Vec<u16> = heirs.iter().filter(|(of, _)| *of == home).map(|&(_, to)| to).collect();
    if to.is_empty() {
        answer.unclaimed_coins += coins;
        answer.unclaimed_food += food as u64;
        return;
    }
    let (n, first) = (to.len(), to[0]);
    for &heir in &to {
        let heir = &mut place.homes[heir as usize];
        heir.coins += coins / n as i64;
        heir.food += food / n as u32;
        heir.goods += goods / n as u32;
    }
    let first = &mut place.homes[first as usize];
    first.coins += coins % n as i64;
    first.food += food % n as u32;
    first.goods += goods % n as u32;
}

/// Children left without a grown person at home go to a grown brother or
/// sister in the place, or else to a home that luck picks, with what their
/// own home held.
fn take_in(place: &mut Place, home: u16, at_home: &mut AtHome, moment: &Moment) {
    let children: Vec<usize> = at_home.of(home).collect();
    let first = children.iter().min().expect("a home with members has people");
    let orphan = place.people[*first];
    let from = moment.settings.grown * 4;
    let same = |a: u32, b: u32| a != NOBODY && a == b;
    let kin = place.people.iter().find(|p| {
        p.home != home
            && p.age(moment.quarter) >= from
            && (same(p.mother, orphan.mother) || same(p.father, orphan.father))
    });
    let to = kin.map(|p| p.home).or_else(|| {
        let n = place.homes.len();
        let start = (moment.luck.draw(orphan.id, Ask::TakenIn, 0) * n as f32) as usize;
        (0..n).map(|i| (start + i) % n).find(|&h| place.homes[h].grown > 0).map(|h| h as u16)
    });
    // (With no grown person left in the whole place, they stay where they are.)
    let Some(to) = to else { return };
    for child in children {
        place.people[child].home = to;
        at_home.moves(child, home, to);
    }
    let left = std::mem::take(&mut place.homes[home as usize]);
    let to = &mut place.homes[to as usize];
    to.members += left.members;
    // (a lodger who takes children in has made it a home)
    to.lodges = false;
    to.coins += left.coins;
    to.food += left.food;
    to.goods += left.goods;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::luck::Luck;

    #[test]
    fn people_stay_as_different_from_each_other_over_the_generations() {
        let s = Settings::default();
        let n = 20_000u32;
        let mut of: Vec<u8> = (0..n).map(|i| (i % 256) as u8).collect();
        let spread = |of: &[u8]| {
            let mean = of.iter().map(|&t| t as f64).sum::<f64>() / n as f64;
            (of.iter().map(|&t| (t as f64 - mean).powi(2)).sum::<f64>() / n as f64).sqrt() / 255.0
        };
        let first = spread(&of);
        for generation in 0..8 {
            let luck = Luck::new(1, generation);
            let parent = |i, which| of[(luck.draw(i, Ask::Founding, which) * n as f32) as usize];
            of = (0..n).map(|i| trait_of(parent(i, 0), parent(i, 1), luck.draw(i, Ask::Traits, 0), &s)).collect();
        }
        println!("spread {first:.3} at first, {:.3} after eight generations", spread(&of));
        assert!(spread(&of) > 0.85 * first);
    }
}
