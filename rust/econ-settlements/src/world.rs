//! People and the settlements they live in, quarter by quarter.

use crate::settings::Settings;
use crate::settlements::Settlements;
use econ_agents::{Conditions, Country, Script, Totals};

pub struct World {
    pub country: Country,
    pub settlements: Settlements,
    /// What things are worth in the country as a whole. (The economy's to say,
    /// once there is one. It doesn't change by itself.)
    pub usual: Conditions,
    /// Changes to what is handed in, such as a bad harvest or a plague.
    pub script: Script,
    /// Every farthing is with somebody, in a purse, or outside: with those who
    /// pay people and sell to them. (Fewer than none there means that more has
    /// come in than gone out since the start.)
    outside: i64,
}

impl World {
    /// Founds a country of `people` people and settles its places.
    pub fn found(people: usize, settings: Settings, seed: u64, cores: usize) -> World {
        let (usual, theirs) = (Conditions::default(), econ_agents::Settings::default());
        let mut country = Country::found(people, &settings.founding, theirs, &usual, seed, cores);
        let settlements = Settlements::around(&mut country, &usual, settings, seed);
        let mut world = World { country, settlements, usual, script: Script::default(), outside: 0 };
        world.outside = -world.country.coins() - world.purses();
        world
    }

    /// Lives one quarter. Panics if people, coins or homes don't add up, which
    /// would be a mistake in the rules.
    pub fn live_a_quarter(&mut self) -> Totals {
        let mut conditions = self.settlements.conditions(&self.country, &self.usual);
        self.script.change(&self.country, &mut conditions);
        let totals = self.country.live_a_quarter(&conditions);
        let (raised, spent) = self.raised_and_spent();
        self.settlements.go_on(&mut self.country, &conditions);
        let (raised, spent) = (self.raised_and_spent().0 - raised, self.raised_and_spent().1 - spent);
        for (settlement, place) in self.settlements.list.iter().zip(&self.country.places) {
            assert_eq!(settlement.people as usize, place.people.len(), "people add up");
            assert!(settlement.lived_in <= settlement.homes, "everybody has a roof");
            assert_eq!(settlement.homes + settlement.fallen, place.founded_with + settlement.built, "homes add up");
            assert!(settlement.purse.coins >= 0, "a purse has no debts");
        }
        assert_eq!(raised, totals.levied, "what is levied goes to the purses");
        // Outside they pay everybody in full, of which a part is levied. They
        // are paid for what people buy and for what purses have built.
        self.outside += totals.spent + totals.unclaimed_coins + spent - (totals.earned + raised);
        assert_eq!(self.country.coins() + self.purses() + self.outside, 0, "coins add up");
        totals
    }

    /// Farthings in the purses of all settlements.
    pub fn purses(&self) -> i64 {
        self.settlements.list.iter().map(|x| x.purse.coins).sum()
    }

    /// Farthings all purses have raised and spent since the start.
    fn raised_and_spent(&self) -> (i64, i64) {
        self.settlements.list.iter().fold((0, 0), |(a, b), x| (a + x.purse.raised, b + x.purse.spent))
    }
}
