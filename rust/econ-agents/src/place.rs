//! A place: its homes and the people in them.

use crate::moving::{Asking, Party, HEARD};
use crate::person::{Person, TRADES};
use std::ops::Range;

/// People and homes are given room in lots of this many. A place that has
/// filled its room asks for another lot, so it can grow without limit.
pub const LOT: usize = 64;

/// The most homes a place can have: a person keeps the number of theirs in
/// two bytes. A city is split into wards well below it.
pub const MOST_HOMES: usize = 1 << 16;

/// Those who come to a place alone lodge with others: so many take up as much
/// room as a family.
pub const LODGERS_A_HOME: u32 = 3;

/// A home: a couple or whoever lives together, with one purse and one store.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Home {
    /// Farthings.
    pub coins: i64,
    /// In store, in thousandths of what a grown person eats in a quarter.
    pub food: u32,
    /// Goods they own, in hundredths of a piece.
    pub goods: u32,
    // This quarter's, worked out afresh each time:
    pub earned: u32,
    /// Farthings it can count on each quarter besides, or has to pay
    /// (`Payment::lasting`).
    pub besides: i32,
    /// What its people need, in the same thousandths (of food, and of
    /// firewood).
    pub need: u32,
    pub members: u16,
    pub grown: u16,
    /// Quarters' living they mean to keep in coins: the average of what its
    /// grown people would keep.
    pub keeps: f32,
    /// Whether it is no more than a room in another's house, for somebody who
    /// came alone. They have a purse of their own.
    pub lodges: bool,
}

/// What is usual among a place's grown people: the averages of last quarter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Usual {
    pub security: f32,
    pub family: f32,
    pub standing: f32,
    /// The share of their days they rest, and how much a day of it gave them.
    pub rest: f32,
    pub rest_gives: f32,
    /// Farthings held a head, and pieces of goods owned.
    pub a_head: f32,
    pub goods: f32,
    /// Against those who govern them, from 0 to 1 (`Person::grievance`).
    pub grievance: f32,
}

impl Default for Usual {
    fn default() -> Usual {
        Usual {
            security: 0.0,
            family: 0.0,
            standing: 0.0,
            rest: 0.0,
            rest_gives: 1.0,
            a_head: 0.0,
            goods: 0.0,
            grievance: 0.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Place {
    pub people: Vec<Person>,
    pub homes: Vec<Home>,
    pub usual: Usual,
    /// What people here think each trade pays, after the levy. It takes them a
    /// while to believe that pay has changed.
    pub told_pay: [f32; TRADES],
    /// What it paid this quarter, after the levy.
    pub(crate) pay: [f32; TRADES],
    /// Grown people in each trade.
    pub workers: [u32; TRADES],
    /// Children learning each trade from a master, and those who will take it up
    /// as the next quarter begins, newcomers on their way included: they hold
    /// places in it too.
    pub apprentices: [u32; TRADES],
    /// The openings that were left when all here had taken theirs.
    pub(crate) openings_left: [u32; TRADES],
    /// Homes with somebody in them (or promised to somebody on their way),
    /// counting so many lodgers as one, and how many there were at the
    /// founding.
    pub households: u32,
    pub founded_with: u32,
    /// Those who lodge with others (or will: they are on their way).
    pub lodgers: u32,
    /// Of the couples who could have set up a home when any last wished to,
    /// the share for whom there was none.
    pub(crate) short_of_homes: f32,
    /// Whether it was founded as a town.
    pub town: bool,
    /// The places its people have heard of, by number.
    pub heard: [u32; HEARD],
    /// Those who asked to move as the last quarter ended, and those who will
    /// come as the next begins.
    pub(crate) asking: Asking,
    pub(crate) expected: Vec<Party>,
    /// Numbers set aside for the newborn (see `Country::set_ids_aside`).
    pub(crate) ids: Range<u32>,
    /// Married women: the most who could give birth in a quarter.
    pub(crate) wives: u32,
}

impl Place {
    pub fn coins(&self) -> i64 {
        self.homes.iter().map(|h| h.coins).sum()
    }

    /// Those on their way here, who will come as the next quarter begins.
    pub fn coming(&self) -> impl Iterator<Item = &Person> {
        self.expected.iter().flat_map(Party::people)
    }

    pub fn food(&self) -> u64 {
        self.homes.iter().map(|h| h.food as u64).sum()
    }

    pub fn add_person(&mut self, person: Person) {
        add(&mut self.people, person);
    }

    /// Adds a home and gives its number.
    pub fn add_home(&mut self, home: Home) -> u16 {
        assert!(self.homes.len() < MOST_HOMES, "a place is full: split it into wards");
        add(&mut self.homes, home);
        (self.homes.len() - 1) as u16
    }
}

/// Adds to a list whose room grows by lots, not by doubling: thousands of
/// places half empty would waste much of the memory.
fn add<T>(list: &mut Vec<T>, item: T) {
    if list.len() == list.capacity() {
        list.reserve_exact(LOT.max(list.len() / 16));
    }
    list.push(item);
}
