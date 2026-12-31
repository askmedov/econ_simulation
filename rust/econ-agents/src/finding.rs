//! Finding people in a place without going over all of it for each one, so
//! that a quarter in a great city takes a person no longer than in a village.

use crate::person::{Person, NOBODY};

/// Nobody's number in a place.
const NONE: u32 = u32::MAX;

/// A few people by number, to be found among all those of a place in one go:
/// however large the place, most people are told apart from them at a glance.
#[derive(Default)]
pub(crate) struct Named {
    /// (the number somebody goes by, what they were noted as), in order.
    list: Vec<(u32, u32)>,
    /// Under the last bits of a number, whether any whose number ends so is in
    /// the list.
    marks: Vec<bool>,
}

impl Named {
    pub fn fill(&mut self, of: impl Iterator<Item = (u32, u32)>) {
        self.list.clear();
        self.list.extend(of.filter(|(id, _)| *id != NOBODY));
        self.list.sort_unstable();
        self.marks.clear();
        self.marks.resize((self.list.len() * 16).next_power_of_two().max(64), false);
        let last = self.marks.len() - 1;
        self.list.iter().for_each(|&(id, _)| self.marks[id as usize & last] = true);
    }

    /// Notes each of `people`, by where they stand, under their own number and
    /// their mother's and father's.
    pub fn fill_with_kin(&mut self, people: impl Iterator<Item = [u32; 3]>) {
        self.fill(people.enumerate().flat_map(|(i, ids)| ids.map(|id| (id, i as u32))));
    }

    #[inline(always)]
    fn may_have(&self, id: u32) -> bool {
        self.marks[id as usize & (self.marks.len() - 1)]
    }

    /// Whether anything may be noted under one of these. (Never wrong when it
    /// says no.)
    #[inline(always)]
    pub fn may_have_any<const N: usize>(&self, ids: [u32; N]) -> bool {
        ids.into_iter().any(|id| self.may_have(id))
    }

    /// All that was noted under a number.
    pub fn noted(&self, id: u32) -> impl Iterator<Item = usize> + '_ {
        let from = if self.may_have(id) { self.list.partition_point(|x| x.0 < id) } else { self.list.len() };
        self.list[from..].iter().take_while(move |x| x.0 == id).map(|x| x.1 as usize)
    }
}

/// Who lives in each home of a place, by their numbers there.
#[derive(Default)]
pub(crate) struct AtHome {
    /// The first of each home, and who comes after each person.
    first: Vec<u32>,
    next: Vec<u32>,
}

impl AtHome {
    pub fn fill(&mut self, people: &[Person], homes: usize) {
        self.first.clear();
        self.first.resize(homes, NONE);
        self.next.clear();
        self.next.resize(people.len(), NONE);
        for (number, p) in people.iter().enumerate().rev() {
            self.next[number] = std::mem::replace(&mut self.first[p.home as usize], number as u32);
        }
    }

    pub fn of(&self, home: u16) -> impl Iterator<Item = usize> + '_ {
        let known = |number: u32| (number != NONE).then_some(number as usize);
        let first = self.first.get(home as usize).copied().unwrap_or(NONE);
        std::iter::successors(known(first), move |&number| known(self.next[number]))
    }

    /// `person` has moved from one home to another.
    pub fn moves(&mut self, person: usize, from: u16, to: u16) {
        let before = self.of(from).find(|&other| self.next[other] == person as u32);
        let after = self.next[person];
        *before.map_or(&mut self.first[from as usize], |other| &mut self.next[other]) = after;
        if self.first.len() <= to as usize {
            self.first.resize(to as usize + 1, NONE);
        }
        self.next[person] = std::mem::replace(&mut self.first[to as usize], person as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_that_is_noted_under_a_number_is_found_and_nothing_else() {
        let noted: Vec<(u32, u32)> = (0..500).map(|i| (i * 7 % 300, i)).collect();
        let mut named = Named::default();
        named.fill(noted.iter().copied());
        for id in 0..2000 {
            let expected = noted.iter().filter(|x| x.0 == id && id != NOBODY).map(|x| x.1 as usize);
            assert!(named.noted(id).eq(expected));
        }
    }

    #[test]
    fn homes_know_who_lives_in_them_after_some_have_moved() {
        let mut people: Vec<Person> =
            (0..200u32).map(|i| Person { id: i + 1, home: (i * 13 % 40) as u16, ..Person::default() }).collect();
        let mut at_home = AtHome::default();
        at_home.fill(&people, 40);
        for i in 0..300 {
            let (person, to) = (i * 31 % 200, (i * 17 % 45) as u16);
            at_home.moves(person, people[person].home, to);
            people[person].home = to;
        }
        for home in 0..45 {
            let mut found: Vec<usize> = at_home.of(home).collect();
            found.sort_unstable();
            assert!(found.into_iter().eq((0..200).filter(|&i| people[i].home == home)));
        }
    }
}
