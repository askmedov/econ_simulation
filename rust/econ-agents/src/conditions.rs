//! What is handed in for each place each quarter, and what comes back.
//!
//! The agents touch the world only here, so any economy that can fill in
//! `Conditions` and take `Answer` can hold them.

use crate::person::TRADES;

/// How a place is this quarter. Coins are counted in farthings (a quarter of
/// a penny), always whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Conditions {
    /// What a practised worker in full health earns in a quarter, by trade.
    pub pay: [f32; TRADES],
    /// Farthings for what a grown person eats in a quarter.
    pub food_price: u32,
    /// Farthings for the firewood a grown person needs in a quarter.
    pub firewood_price: u32,
    /// Farthings for one piece of goods.
    pub goods_price: u32,
    /// How much illness is about (1 = the usual).
    pub illness: f32,
    /// How many more each trade has room for this quarter.
    pub openings: [u32; TRADES],
    /// How many more homes there are: for new couples, and what they leave for
    /// newcomers, promised as the quarter ends.
    pub homes: u32,
    /// How many a healer has time to see this quarter, and the fee.
    pub healer_room: u32,
    pub healer_fee: u32,
}

impl Default for Conditions {
    /// An ordinary quarter around 1300: a couple who both work earn about a
    /// third more than a family of four or five needs to live. No trade has
    /// an opening, no home is to be had and no healer has time: that depends
    /// on the place (see `StandIn`).
    fn default() -> Conditions {
        Conditions {
            pay: [190.0, 180.0, 220.0, 300.0, 260.0],
            food_price: 60,
            firewood_price: 10,
            goods_price: 12,
            illness: 1.0,
            openings: [0; TRADES],
            homes: 0,
            healer_room: 0,
            healer_fee: 20,
        }
    }
}

/// What a place's people did this quarter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    /// Grown people in each trade.
    pub workers: [u32; TRADES],
    /// The work they did, in thousandths of a practised worker in full
    /// health.
    pub work: [u64; TRADES],
    /// Farthings they were paid.
    pub earned: i64,
    /// Food and firewood bought, in thousandths of a grown person's quarter;
    /// goods in pieces.
    pub food_bought: u64,
    pub firewood_bought: u64,
    pub goods_bought: u64,
    /// Farthings spent on each.
    pub food_spent: i64,
    pub firewood_spent: i64,
    pub goods_spent: i64,
    /// How many wanted into each trade, and how many of them got in.
    pub wanted_in: [u32; TRADES],
    pub got_in: [u32; TRADES],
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
}

impl Answer {
    /// All farthings paid out.
    pub fn spent(&self) -> i64 {
        self.food_spent + self.firewood_spent + self.goods_spent + self.fees + self.journeys + self.setting_up
    }
}
