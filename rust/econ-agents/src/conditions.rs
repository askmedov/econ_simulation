//! What is handed in for each place each quarter, and what comes back.
//!
//! The agents touch the world only here, so any economy that can fill in
//! `Conditions` and take `Answer` can hold them.

use crate::person::{Person, TRADES};

/// How a place is this quarter. Coins are counted in farthings (a quarter of
/// a penny), always whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Conditions {
    /// What a practised worker in full health earns in a quarter, by trade,
    /// before the levy. (A trade that isn't there pays nothing.)
    pub pay: [f32; TRADES],
    /// The share of all pay that is taken, from 0 to 1, by whoever governs the
    /// place. (Were it hidden in lower pay, nobody could tell it from bad
    /// times.)
    pub levy: f32,
    /// Farthings for what a grown person eats in a quarter.
    pub food_price: u32,
    /// Farthings for the firewood a grown person needs in a quarter.
    pub firewood_price: u32,
    /// Farthings for one piece of goods.
    pub goods_price: u32,
    /// How much illness is about (1 = the usual).
    pub illness: f32,
    /// The chance of being killed this quarter by what doesn't ask how healthy
    /// one is, a plague or a war (0 = the usual).
    pub danger: f32,
    /// How much a day's rest gives (1 = the usual): more where there is a
    /// tavern, a green or a feast to spend it at.
    pub rest_gives: f32,
    /// How many times as fast as usual grief passes, where something comforts
    /// people.
    pub comfort: f32,
    /// Food for so many grown people for the quarter, for those who can't buy
    /// what they need, the hungriest first. What nobody needs isn't used.
    pub relief: u32,
    /// Coins to and from the homes of some of its people.
    pub payments: Vec<Payment>,
    /// Farthings robbing others brings in a quarter. At 0 nobody robs.
    pub crime_brings: u32,
    /// The chance of being caught at it in a quarter, times how bad that is (1
    /// is death).
    pub crime_risk: f32,
    /// People who are killed this quarter, by number: robbed or robber. (Those
    /// who no longer live here are passed over.)
    pub killed: Vec<u32>,
    /// How many more each trade has room for this quarter: grown people and
    /// apprentices alike.
    pub openings: [u32; TRADES],
    /// How many more homes there are: for new couples, and what they leave for
    /// newcomers, promised as the quarter ends.
    pub homes: u32,
    /// How many newcomers are let in, whatever homes there are: a family
    /// counts as one, and so does somebody who comes alone. (Those of the place
    /// marry all the same.)
    pub newcomers: u32,
    /// How many a healer has time to see this quarter, and the fee.
    pub healer_room: u32,
    pub healer_fee: u32,
    /// How many there are seats for at school, and the fee for a quarter.
    pub school_room: u32,
    pub school_fee: u32,
    /// What a master asks for taking on an apprentice from outside the trade.
    pub apprentice_fee: u32,
}

impl Default for Conditions {
    /// An ordinary quarter around 1300: a couple who both work earn about a
    /// third more than a family of four or five needs to live. No trade has
    /// an opening, no home is to be had and no healer or teacher has time: that
    /// depends on the place (see `StandIn`).
    fn default() -> Conditions {
        Conditions {
            pay: [190.0, 180.0, 220.0, 300.0, 260.0, 0.0, 0.0, 0.0],
            levy: 0.0,
            food_price: 60,
            firewood_price: 10,
            goods_price: 12,
            illness: 1.0,
            danger: 0.0,
            rest_gives: 1.0,
            comfort: 1.0,
            relief: 0,
            payments: Vec::new(),
            crime_brings: 0,
            crime_risk: 0.0,
            killed: Vec::new(),
            openings: [0; TRADES],
            homes: 0,
            newcomers: u32::MAX,
            healer_room: 0,
            healer_fee: 20,
            school_room: 0,
            school_fee: 20,
            apprentice_fee: 60,
        }
    }
}

impl Conditions {
    /// What is left of the pay in each trade after the levy.
    pub(crate) fn take_home(&self) -> [f32; TRADES] {
        self.pay.map(|pay| pay * (1.0 - self.levy))
    }
}

/// Coins paid to somebody's home, or taken from it: what a mill earns its
/// owner, a guard's wages, rent. Once pay has come in, and before anything is
/// bought.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Payment {
    /// The number somebody goes by (`Person::id`).
    pub person: u32,
    /// Farthings: to their home, or from it if below 0. Never more is taken
    /// than it holds.
    pub coins: i64,
    /// Whether they can count on as much every quarter, as on rent or wages, or
    /// it is for this once, as a gift or a fine.
    pub lasting: bool,
}

/// Somebody who held an office until they died or moved away, as they were
/// then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeftOffice {
    pub person: Person,
    pub died: bool,
}

/// What a place's people did this quarter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    /// Grown people in each trade, and apprentices.
    pub workers: [u32; TRADES],
    pub apprentices: [u32; TRADES],
    /// The work they did (and children helping), in thousandths of a practised
    /// worker in full health.
    pub work: [u64; TRADES],
    /// Farthings they were paid, after the levy; and the farthings levied.
    pub earned: i64,
    pub levied: i64,
    /// Farthings paid to homes and taken from them (`Conditions::payments`), and
    /// what is left of those that couldn't be made, or not in full: the home
    /// held too little, or nobody of that number lives here any more.
    pub given: i64,
    pub taken: i64,
    pub unpaid: Vec<Payment>,
    /// Food given to those who couldn't buy it, in thousandths of a grown
    /// person's quarter, and how many people live in the homes that got some.
    pub relief_used: u64,
    pub relieved: u32,
    /// Those who rob others this quarter, by number (`Conditions::crime_brings`).
    /// Whom they rob, and what comes of it, is not worked out here.
    pub robbers: Vec<u32>,
    /// Food and firewood bought, in thousandths of a grown person's quarter;
    /// goods in pieces.
    pub food_bought: u64,
    pub firewood_bought: u64,
    pub goods_bought: u64,
    /// Farthings spent on each.
    pub food_spent: i64,
    pub firewood_spent: i64,
    pub goods_spent: i64,
    /// How many wanted into each trade, how many grown people got in, how many
    /// children were apprenticed, and the farthings their masters asked.
    pub wanted_in: [u32; TRADES],
    pub got_in: [u32; TRADES],
    pub apprenticed: [u32; TRADES],
    pub premiums: i64,
    /// How many went to school, how many more wanted to, how many began, and
    /// the farthings paid in fees.
    pub pupils: u32,
    pub wanted_to_study: u32,
    pub began_to_study: u32,
    pub school_fees: i64,
    /// How often a mother or father said no to a child's school or
    /// apprenticeship, or couldn't pay for it after all.
    pub parents_refused: u32,
    /// How many asked for a healer, how many were seen, and the farthings
    /// they paid.
    pub asked_healer: u32,
    pub saw_healer: u32,
    pub fees: i64,
    /// How many asked to move away (a couple counts once), and how many more
    /// would have, had their wife or husband not objected.
    pub wanted_to_go: u32,
    pub objected: u32,
    /// How many went as the quarter began (having asked the quarter before),
    /// and the farthings they paid for the journey and took along; how many
    /// came, and the farthings they brought.
    pub went: u32,
    pub journeys: i64,
    pub took_along: i64,
    pub came: u32,
    pub brought: i64,
    /// How many live in a room in somebody else's house, having come alone.
    pub lodgers: u32,
    /// Farthings and food left by people with nobody here to inherit.
    pub unclaimed_coins: i64,
    pub unclaimed_food: u64,
    /// Couples who married; how many proposals were turned down, and how many
    /// were agreed on by people with no home to go to, or not the means to set
    /// one up.
    pub weddings: u32,
    pub turned_down: u32,
    pub no_home_to_marry: u32,
    /// Homes set up by new couples, and the farthings it cost.
    pub new_homes: u32,
    pub setting_up: i64,
    /// How often a couple held back from having a child when one might have
    /// come (it doesn't always work).
    pub held_back: u32,
    pub births: u32,
    pub deaths: u32,
    pub left_office: Vec<LeftOffice>,
}

impl Answer {
    /// All farthings paid out.
    pub fn spent(&self) -> i64 {
        let living = self.food_spent + self.firewood_spent + self.goods_spent;
        let learning = self.premiums + self.school_fees;
        living + learning + self.fees + self.journeys + self.setting_up
    }
}
