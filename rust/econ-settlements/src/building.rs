//! What can stand in a settlement, besides homes.
//!
//! Only what changes something its people feel. (Taverns, greens and churches
//! wait until a place can say how much a day's rest gives there; walls until
//! there is something to fear.)

/// In the order neighbours see to them, as long as there is no council.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Building {
    /// Plots for more homes.
    Street,
    Well,
    /// Those with no nearer one come to trade here.
    MarketPlace,
    /// Drains and paved streets, for a hundred people.
    Drains,
    HealersHouse,
    Mill,
    /// To the market the place trades at.
    Road,
    School,
    /// Its beds for a hundred people.
    Hospital,
}

pub const BUILDINGS: usize = 9;

impl Building {
    pub const ALL: [Building; BUILDINGS] = [
        Building::Street,
        Building::Well,
        Building::MarketPlace,
        Building::Drains,
        Building::HealersHouse,
        Building::Mill,
        Building::Road,
        Building::School,
        Building::Hospital,
    ];

    /// Whether most of the good it does comes years later.
    pub(crate) fn lasts(self) -> bool {
        matches!(self, Building::Drains | Building::Road | Building::School | Building::Hospital)
    }

    pub fn name(self) -> &'static str {
        ["street", "well", "market place", "drains", "healer's house", "mill", "road", "school", "hospital"]
            [self as usize]
    }
}
