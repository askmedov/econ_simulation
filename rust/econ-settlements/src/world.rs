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
}

impl World {
    /// Founds a country of `people` people and settles its places.
    pub fn found(people: usize, settings: Settings, seed: u64, cores: usize) -> World {
        let (usual, theirs) = (Conditions::default(), econ_agents::Settings::default());
        let mut country = Country::found(people, &settings.founding, theirs, &usual, seed, cores);
        let settlements = Settlements::around(&mut country, settings, seed);
        World { country, settlements, usual, script: Script::default() }
    }

    /// Lives one quarter. Panics if people, coins or homes don't add up, which
    /// would be a mistake in the rules.
    pub fn live_a_quarter(&mut self) -> Totals {
        let mut conditions = self.settlements.conditions(&self.country, &self.usual);
        self.script.change(&self.country, &mut conditions);
        let totals = self.country.live_a_quarter(&conditions);
        self.settlements.go_on(&mut self.country);
        for (settlement, place) in self.settlements.list.iter().zip(&self.country.places) {
            assert_eq!(settlement.people as usize, place.people.len(), "people add up");
            assert!(settlement.lived_in <= settlement.homes, "everybody has a roof");
            assert_eq!(settlement.homes + settlement.fallen, place.founded_with + settlement.built, "homes add up");
        }
        totals
    }
}
