//! What a place would tell of itself.
//!
//! Everybody in it is a real person of the simulation. They have no names of
//! their own, only numbers, so they are called something that goes with theirs.

use crate::building::Building;
use crate::industry::Industry;
use crate::kind::Kind;
use crate::say::Rule;
use econ_agents::person::{Person, TRADES};
use std::fmt;

/// Somebody, as they were at the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who {
    pub id: u32,
    pub female: bool,
    pub trade: u8,
    pub years: u8,
}

impl Who {
    pub fn of(p: &Person, quarter: i32) -> Who {
        Who { id: p.id, female: p.female, trade: p.trade, years: p.years(quarter).clamp(0, 255) as u8 }
    }

    /// A first name, and what they are known by. (Around 1300 that seldom
    /// passed from parents to children.)
    pub fn name(&self) -> String {
        #[rustfmt::skip]
        const HE: [&str; 24] = [
            "John", "William", "Robert", "Richard", "Thomas", "Walter", "Henry", "Adam", "Roger", "Hugh", "Ralph",
            "Simon", "Nicholas", "Peter", "Gilbert", "Stephen", "Geoffrey", "Philip", "Alan", "Reginald", "Edmund",
            "Laurence", "Martin", "Elias",
        ];
        #[rustfmt::skip]
        const SHE: [&str; 24] = [
            "Alice", "Matilda", "Agnes", "Margaret", "Joan", "Isabel", "Emma", "Cecily", "Christina", "Juliana",
            "Beatrice", "Edith", "Margery", "Mabel", "Ellen", "Lucy", "Amice", "Felicia", "Sarah", "Avice", "Denise",
            "Rose", "Clarice", "Petronilla",
        ];
        #[rustfmt::skip]
        const KNOWN_BY: [&str; 32] = [
            "Attwell", "Hill", "Ford", "Green", "Wood", "Brook", "Townsend", "Marsh", "Lane", "Heath", "Field",
            "Bridge", "Moor", "Stone", "Ash", "Oake", "Nash", "Long", "Short", "Brown", "White", "Black", "Reed",
            "Young", "Wise", "Strong", "Swift", "Fox", "Crane", "Bull", "Lamb", "Peacock",
        ];
        let mixed = self.id.wrapping_mul(0x9E37_79B1);
        let first = (mixed >> 16) as usize % 24;
        let known_by = KNOWN_BY[(mixed >> 8) as usize % 32];
        format!("{} {known_by}", if self.female { SHE[first] } else { HE[first] })
    }
}

impl fmt::Display for Who {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        const WHO: [&str; TRADES] =
            ["farmer", "woodcutter", "craftsman", "healer", "teacher", "builder", "innkeeper", "guard"];
        write!(f, "{} ({}, {})", self.name(), WHO[self.trade as usize], self.years)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Became {
        kind: Kind,
        rose: bool,
    },
    /// The first of its kind stands.
    Built(Building),
    KnownFor(Industry),
    /// Most of the first of its kind belongs to somebody now, alone or with
    /// others, who take a price for it.
    Private {
        what: Building,
        who: Who,
        alone: bool,
    },
    /// Food is laid in for bad years.
    LaysInFood,
    /// It lost so many hundredths of its people in a year.
    Lost(u8),
    /// It has been governed like this for five years.
    Governed(Rule),
    /// So many robbers took what they could, or were driven off, and some of
    /// them caught.
    Raided {
        robbers: u8,
    },
    DroveOff {
        robbers: u8,
        caught: u8,
    },
    /// Somebody is to lead the guards.
    Captain(Who),
    WentHome(Who),
    SeizedPower(Who),
    /// A ruler died, or went away, and a child of theirs rules now, or nobody.
    Heir {
        who: Who,
        after: Who,
        died: bool,
    },
    NobodyAfter {
        after: Who,
        died: bool,
    },
    SteppedDown(Who),
    /// So many hundredths of the grown rose, against a ruler or a council.
    Rose {
        joined: u8,
        against: Option<Who>,
        won: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    /// Quarters since the start.
    pub quarter: i32,
    pub what: What,
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let goes = |died: bool| if died { "dies" } else { "goes away" };
        write!(f, "year {:>3}: ", (self.quarter.max(1) + 3) / 4)?;
        match self.what {
            What::Became { kind: Kind::Empty, .. } => write!(f, "the last of its people are gone"),
            What::Became { kind, rose: true } => write!(f, "it has become a {}", kind.name()),
            What::Became { kind, rose: false } => write!(f, "it is no more than a {}", kind.name()),
            What::Built(what) => write!(f, "the first {} stands", what.name()),
            What::KnownFor(industry) => write!(f, "it is known for its {}", industry.name()),
            What::Private { what, who, alone: true } => {
                write!(f, "{who} owns a {} now, and takes a price", what.name())
            }
            What::Private { what, who, .. } => {
                write!(f, "{who} and others own a {} now, and take a price", what.name())
            }
            What::LaysInFood => write!(f, "food is laid in for bad years"),
            What::Lost(hundredths) => write!(f, "{hundredths}% of its people died or left within a year"),
            What::Governed(rule) => f.write_str(match rule {
                Rule::Democracy => "the many have the say",
                Rule::Aristocracy => "a few families have the say",
                Rule::Merchants => "a few rich have the say",
                Rule::Scholars => "a few learned have the say",
                Rule::Lordship => "one family has the say",
                Rule::Dictatorship => "one has the say, who has the guards",
            }),
            What::Raided { robbers } => write!(f, "{robbers} robbers empty homes and get away with it"),
            What::DroveOff { robbers, caught } => {
                write!(f, "the guards drive off {robbers} robbers, and catch {caught}")
            }
            What::Captain(who) => write!(f, "{who} leads the guards"),
            What::WentHome(who) => write!(f, "the danger is past, and {who} sends the guards home"),
            What::SeizedPower(who) => write!(f, "the danger is past, but {who} keeps the guards, and rules"),
            What::Heir { who, after, died } => write!(f, "{after} {}, and their child {who} rules", goes(died)),
            What::NobodyAfter { after, died } => write!(f, "{after} {}, and nobody rules after them", goes(died)),
            What::SteppedDown(who) => write!(f, "{who} can rule alone no longer"),
            What::Rose { joined, against, won } => {
                write!(f, "{joined}% of the grown rise against ")?;
                match against {
                    Some(who) => write!(f, "{who}")?,
                    None => write!(f, "the council")?,
                }
                f.write_str(if won { ", and throw them out" } else { ", and the guards put them down" })
            }
        }
    }
}
