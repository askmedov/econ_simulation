//! From an empty site to a major city.

/// What a settlement has become. It is earned by the people and the buildings
/// it has had for a while, and can be lost (see `Settlement::judge`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Nobody lives there (any more).
    #[default]
    Empty,
    RoadsideHouse,
    Hamlet,
    Village,
    Town,
    City,
}

pub const KINDS: usize = 6;

impl Kind {
    pub const ALL: [Kind; KINDS] =
        [Kind::Empty, Kind::RoadsideHouse, Kind::Hamlet, Kind::Village, Kind::Town, Kind::City];

    pub fn name(self) -> &'static str {
        ["empty site", "roadside house", "hamlet", "village", "town", "major city"][self as usize]
    }

    /// One mark for each, to draw a map with.
    pub fn mark(self) -> char {
        [' ', '.', 'o', 'v', 'T', 'C'][self as usize]
    }

    pub(crate) fn above(self) -> Option<Kind> {
        Kind::ALL.get(self as usize + 1).copied()
    }

    pub(crate) fn below(self) -> Kind {
        Kind::ALL[(self as usize).saturating_sub(1)]
    }
}
