//! Births and deaths carried out, and what they mean to those who are left:
//! grief, widowhood, inheriting, orphans taken in.

use crate::conditions::Answer;
use crate::life::{Moment, Notes};
use crate::luck::Ask;
use crate::person::{Person, COARSE, FINE, NOBODY};
use crate::place::Place;
use crate::settings::OLDEST;
use crate::totals::Totals;

/// Lists used while seeing to a place's dead.
#[derive(Default)]
pub(crate) struct Lists {
    dead: Vec<Dead>,
    /// (home of the dead, home of a child of theirs)
    heirs: Vec<(u16, u16)>,
}

#[derive(Clone, Copy)]
struct Dead {
    id: u32,
    mother: u32,
    father: u32,
    home: u16,
    child: bool,
}

/// The children born this quarter.
pub(crate) fn births(place: &mut Place, moment: &Moment, notes: &Notes, answer: &mut Answer) {
    let s = moment.settings;
    for &number in &notes.mothers {
        let id = place.ids.next().expect("enough numbers were set aside for the newborn");
        let mother = &mut place.people[number as usize];
        mother.children = mother.children.saturating_add(1);
        let mother = *mother;
        let father = place.people.iter_mut().find(|p| p.id == mother.spouse).map(|p| {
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
            // (it will take up its mother's trade or its father's)
            trade: if female { mother.trade } else { father.trade },
            female,
            ..Person::default()
        };
        let (hers, his) = (mother.traits(), father.traits());
        child.set_traits(std::array::from_fn(|t| {
            let differs = (moment.luck.draw(id, Ask::Traits, t as u32) * 2.0 - 1.0) * s.traits_differ;
            let middle = (hers[t] as f32 + his[t] as f32) / 2.0;
            (middle + differs * COARSE + 0.5).clamp(0.0, COARSE) as u8
        }));
        let home = &mut place.homes[mother.home as usize];
        home.members += 1;
        place.add_person(child);
    }
    answer.births = notes.mothers.len() as u32;
}

/// Those who died this quarter are mourned, inherited from and taken away,
/// and children left alone are taken in.
pub(crate) fn deaths(place: &mut Place, moment: &Moment, notes: &mut Notes, answer: &mut Answer, totals: &mut Totals) {
    let dying = &notes.dying;
    answer.deaths = dying.len() as u32;
    if dying.is_empty() {
        return;
    }
    let from = moment.settings.grown * 4;
    let Lists { dead, heirs } = &mut notes.kin;
    dead.clear();
    heirs.clear();
    for &number in dying {
        let p = &place.people[number as usize];
        let child = p.age(moment.quarter) < from;
        totals.deaths_by_age[(p.years(moment.quarter) as usize).min(OLDEST)] += 1;
        dead.push(Dead { id: p.id, mother: p.mother, father: p.father, home: p.home, child });
        let home = &mut place.homes[p.home as usize];
        home.members -= 1;
        home.grown -= !child as u16;
    }

    // Taken away: the last in the list takes the room of each. (From the
    // back, so that the numbers still to come stay right.)
    for &number in dying.iter().rev() {
        place.people.swap_remove(number as usize);
    }

    // Most people have lost nobody. A small table says so at a glance: under
    // the last bits of a number, whether anybody whose number ends so has
    // died, or has lost a child.
    const MARKS: usize = 1024;
    const DIED: u8 = 1;
    const LOST_CHILD: u8 = 2;
    let mut marks = [0u8; MARKS];
    let mark = |id: u32| id as usize % MARKS;
    for d in dead.iter() {
        marks[mark(d.id)] |= DIED;
        marks[mark(d.mother)] |= LOST_CHILD;
        marks[mark(d.father)] |= LOST_CHILD;
    }

    let mourns = |p: &mut Person, apart: bool| {
        let grief = if apart { moment.settings.grief_apart } else { 1.0 };
        p.grief = p.grief.max((grief * COARSE) as u8);
    };
    for p in &mut place.people {
        let died = marks[mark(p.spouse)] | marks[mark(p.mother)] | marks[mark(p.father)];
        if died & DIED == 0 && marks[mark(p.id)] & LOST_CHILD == 0 {
            continue;
        }
        for d in dead.iter() {
            if p.id == d.mother || p.id == d.father {
                p.children = p.children.saturating_sub(1);
                mourns(p, !d.child);
            }
            if p.spouse == d.id {
                p.spouse = NOBODY;
                mourns(p, false);
            }
            if p.mother == d.id || p.father == d.id {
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
    for d in dead.iter() {
        let left = &place.homes[d.home as usize];
        if left.members > 0 && left.grown == 0 {
            take_in(place, d.home, moment);
        }
    }
}

/// An emptied home's coins and food go to the children of its dead who live
/// in the place, each an equal share. With none, they are nobody's here: they
/// go out of the agents' hands (to a lord, around 1300).
fn pass_on(place: &mut Place, home: u16, heirs: &[(u16, u16)], answer: &mut Answer) {
    let left = &mut place.homes[home as usize];
    let (coins, food) = (std::mem::take(&mut left.coins), std::mem::take(&mut left.food));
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
    }
    let first = &mut place.homes[first as usize];
    first.coins += coins % n as i64;
    first.food += food % n as u32;
}

/// Children left without a grown person at home go to a grown brother or
/// sister in the place, or else to a home that luck picks, with what their
/// own home held.
fn take_in(place: &mut Place, home: u16, moment: &Moment) {
    let orphan = *place.people.iter().find(|p| p.home == home).expect("a home with members has people");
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
    for p in place.people.iter_mut().filter(|p| p.home == home) {
        p.home = to;
    }
    let left = std::mem::take(&mut place.homes[home as usize]);
    let to = &mut place.homes[to as usize];
    to.members += left.members;
    to.coins += left.coins;
    to.food += left.food;
}
