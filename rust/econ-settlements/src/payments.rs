//! Coins that go to single homes, or are taken from them, and what for. Every
//! farthing comes from somewhere.

use crate::building::Building;
use econ_agents::{Answer, Payment};

/// What a payment is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum For {
    /// It is taken from a home by somebody of this place and number.
    Taken {
        place: u32,
        by: u32,
    },
    /// What they get of it, the quarter after.
    Loot,
    /// What a thief pays to the purse.
    Fine,
    /// What an owner earns from those who use what is theirs.
    Earnings,
    /// Somebody pays for a part of a building, and owns it: one that is built
    /// for it, or one the purse sells.
    Builds {
        what: Building,
        part: f32,
    },
    Buys {
        what: Building,
        part: f32,
    },
}

/// Farthings that have gone from one to another since the start.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flows {
    /// Taken by thieves and robbers, and brought to their homes.
    pub stolen: i64,
    pub looted: i64,
    /// From homes to the purse: fines, and for parts of buildings it sold.
    pub fined: i64,
    pub bought: i64,
    /// To owners, from those who use what is theirs; and from them to those who
    /// built it.
    pub earned: i64,
    pub built: i64,
    /// To the purse for food from the granary.
    pub granary: i64,
}

impl Flows {
    /// What homes were given and what was taken from them, what came into the
    /// purse besides the levy, what came from outside (where those are who sell
    /// to people and are paid for it), and what is hidden.
    pub(crate) fn by_side(&self) -> [i64; 5] {
        [
            self.looted + self.earned,
            self.stolen + self.fined + self.bought + self.built,
            self.fined + self.bought + self.granary,
            self.earned + self.granary - self.built,
            self.stolen - self.looted,
        ]
    }
}

/// What is paid to homes and taken from them in the coming quarter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dues {
    pub list: Vec<(Payment, For)>,
}

impl Dues {
    pub(crate) fn give(&mut self, person: u32, coins: i64, what_for: For) {
        if coins > 0 {
            let lasting = what_for == For::Earnings;
            self.list.push((Payment { person, coins, lasting }, what_for));
        }
    }

    /// These coins are taken from somebody's home. (Only once from anybody, so
    /// that one can tell which of it couldn't be made.)
    pub(crate) fn take(&mut self, person: u32, coins: i64, what_for: For) -> bool {
        let may = coins > 0 && !self.list.iter().any(|(x, _)| x.person == person && x.coins < 0);
        if may {
            self.list.push((Payment { person, coins: -coins, lasting: false }, what_for));
        }
        may
    }

    /// What was due, and how much of it was paid: farthings to a home, or from
    /// it if below 0.
    pub(crate) fn settled(&mut self, answer: &Answer) -> Vec<(Payment, For, i64)> {
        // (those that couldn't be made in full come back in the same order)
        let mut unpaid = answer.unpaid.iter().peekable();
        let made = |(payment, what_for): (Payment, For)| {
            let left = unpaid.next_if(|x| x.person == payment.person && x.coins.signum() == payment.coins.signum());
            (payment, what_for, payment.coins - left.map_or(0, |x| x.coins))
        };
        std::mem::take(&mut self.list).into_iter().map(made).collect()
    }
}
