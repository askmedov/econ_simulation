//! What is made for the whole country, and where: at the mine, the spring or
//! the clay pit, or in towns among the sheep.
//!
//! The country wants only so much of each. The work goes to where a day of it
//! brings most. Deeper pits bring less, the richest first, so it slowly spreads
//! from those to others.

use crate::land::Terrain;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Industry {
    /// Dug and smelted in the hills.
    Iron,
    Lead,
    Coal,
    /// Boiled at brine springs.
    Salt,
    /// Fired where there is clay.
    Pottery,
    /// Woven in market towns, from the wool of the sheep around.
    Cloth,
}

pub const INDUSTRIES: usize = 6;

impl Industry {
    pub const ALL: [Industry; INDUSTRIES] =
        [Industry::Iron, Industry::Lead, Industry::Coal, Industry::Salt, Industry::Pottery, Industry::Cloth];

    pub fn name(self) -> &'static str {
        ["iron", "lead", "coal", "salt", "pottery", "cloth"][self as usize]
    }

    /// One mark for each, to draw a map with.
    pub fn mark(self) -> char {
        ['i', 'l', 'c', 's', 'p', 'w'][self as usize]
    }
}

/// How much of something is wanted, and where it is found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// One worker makes enough for so many people.
    pub feeds: f32,
    /// (Cloth isn't found: it is made where there is wool.)
    pub found: Option<Found>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub terrains: &'static [Terrain],
    /// In this share of the places in such country, in patches so many steps
    /// across.
    pub share: f32,
    pub patch: f32,
    /// How much more the richest brings for a day's work than the poorest.
    pub richest: f32,
    /// Workers' quarters after which a usual one has brought up half of what is
    /// easy to get, and how many times more or less there may be in others.
    /// (Springs and clay don't run out.)
    pub lasts: f32,
    pub spread: f32,
}

/// Something in the ground beside a settlement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deposit {
    pub industry: Industry,
    /// What a day's work brought when it was opened, against a poor one.
    pub rich: f32,
    /// How much there is, against the usual. (No more in a rich one: it is dug
    /// faster, so it is the first to wane.)
    pub size: f32,
    /// Workers' quarters spent in it.
    pub dug: f32,
}

impl Deposit {
    /// What a day's work brings now. (Half as deep again, three quarters of it
    /// and so on: with the square root of the depth, as in the older engine.)
    pub fn yields(&self, plans: &[Plan; INDUSTRIES]) -> f32 {
        let lasts = plans[self.industry as usize].found.map_or(f32::INFINITY, |found| found.lasts);
        self.rich / (1.0 + self.dug / (lasts * self.size)).sqrt()
    }

    /// How large a share of the country's orders it gets, against others: twice
    /// as good gets four times as many (as `cheaper_makers` in that engine).
    pub(crate) fn draws(&self, plans: &[Plan; INDUSTRIES]) -> f32 {
        self.yields(plans).powi(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn mines_wane_as_they_are_dug_and_springs_do_not() {
        let plans = &Settings::default().industries;
        let yields = |industry, dug| Deposit { industry, rich: 1.0, size: 1.0, dug }.yields(plans);
        assert_eq!(yields(Industry::Coal, 0.0), 1.0);
        let lasts = plans[Industry::Coal as usize].found.unwrap().lasts;
        assert!((yields(Industry::Coal, lasts) - 0.5f32.sqrt()).abs() < 0.001);
        assert!(yields(Industry::Coal, 10.0 * lasts) < 0.35);
        assert_eq!(yields(Industry::Salt, 1e9), 1.0);
    }
}
