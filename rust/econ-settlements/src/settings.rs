//! Every number of the rules. All are starting guesses to calibrate, except
//! where the design says they were measured.

use crate::building::{Building, BUILDINGS};
use crate::kind::{Kind, KINDS};
use econ_agents::founding::Founding;

/// What one of a building takes, and whom it is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Work to build it, in workers' quarters.
    pub cost: f32,
    /// How many people one is enough for. (Of streets, how many homes; one
    /// market place or road is enough for all.)
    pub serves: f32,
    /// The least kind of settlement that builds it.
    pub from: Kind,
}

#[derive(Clone, Debug)]
pub struct Settings {
    /// How the first people are spread over the places.
    pub founding: Founding,

    // --- Land ---
    /// Fields give a usual living to this share of the grown people a place is
    /// founded with, and woods to this share.
    pub fields: f32,
    pub woods: f32,
    /// Nobody walks more than about an hour to a field: beyond so many grown
    /// people a place has no more land than others.
    pub fields_most: f32,
    /// How much more or less land than usual a place may have.
    pub uneven: f32,
    /// With twice the farmers on the same land each earns this power of a half
    /// of what they did; and with few, at most so many times the usual.
    pub crowded_land: f32,
    pub land_most: f32,

    // --- Crafts ---
    /// One craftsman lives off so many people of the place itself, off so many
    /// whose market it is, and off so many whose city it is.
    pub home_custom: f32,
    pub market_custom: f32,
    pub city_custom: f32,
    /// With twice the craftsmen for the same custom each earns this power of a
    /// half; and with few, at most so many times the usual.
    pub shared_custom: f32,
    pub custom_most: f32,

    // --- Healers and teachers ---
    /// The share of grown people there is work for in healing and teaching, if
    /// they have houses to do it in, for so many each.
    pub healers: f32,
    pub teachers: f32,
    pub work_a_house: f32,
    /// How many a healer has time for in a quarter, and pupils a teacher; and
    /// how many more patients where there are hospital beds for all.
    pub patients: f32,
    pub pupils: f32,
    pub hospital_patients: f32,

    // --- Markets and cities ---
    /// A village lays out a market place if so many people would be nearer to
    /// it than to any other, and as many stay with those it takes them from; one
    /// is kept up as long as so many come.
    pub market_opens: f32,
    pub market_keeps: f32,
    /// The same for a market town that becomes a city others look to. (There is
    /// always one.)
    pub city_opens: f32,
    pub city_keeps: f32,

    // --- Homes ---
    /// Homes a grown person and a craftsman can put up in a quarter, beside
    /// their other work.
    pub raised_by_all: f32,
    pub raised_by_craftsmen: f32,
    /// The share of empty homes that fall down in a quarter.
    pub empty_fall: f32,
    /// Homes that need no street.
    pub plots_by_the_road: f32,

    // --- Other buildings ---
    pub plans: [Plan; BUILDINGS],
    /// The share of its cost a building wears by in a quarter.
    pub wear: f32,
    /// The most of their days people give to building and upkeep, for which
    /// nobody pays them. (Until there is a purse.)
    pub common_work: f32,
    /// How much less illness there is with wells, drains and hospital beds for
    /// all; and how much cheaper mills make food.
    pub wells_help: f32,
    pub drains_help: f32,
    pub hospital_helps: f32,
    pub mills_help: f32,

    // --- What size costs ---
    /// Up to so many people a place isn't crowded.
    pub uncrowded: f32,
    /// How much more illness, and how much dearer food, with every doubling
    /// beyond. Small places have less illness, but no less than `least_ill`.
    pub crowding_ills: f32,
    pub least_ill: f32,
    pub food_from_afar: f32,
    /// How much dearer goods are for each step to the market, and the share of
    /// it a road takes off.
    pub goods_from_afar: f32,
    pub road_helps: f32,

    // --- Kinds ---
    /// The people each kind takes.
    pub people_from: [u32; KINDS],
    /// Quarters it must have had the people and buildings of the next kind; and
    /// quarters with less than this share of its own until it is lost.
    pub earned_after: u8,
    pub lost_after: u8,
    pub lost_below: f32,
    /// How much of a building is enough for a kind that has to have it.
    pub enough: f32,
}

impl Settings {
    pub fn plan(&self, what: Building) -> &Plan {
        &self.plans[what as usize]
    }
}

impl Default for Settings {
    fn default() -> Settings {
        let plan = |cost, serves, from| Plan { cost, serves, from };
        const ONE: f32 = f32::INFINITY;
        Settings {
            founding: Founding { village: (10, 890), town: 2500, town_every: 25, ..Founding::default() },
            fields: 0.8,
            woods: 0.084,
            fields_most: 400.0,
            uneven: 0.25,
            crowded_land: 0.4,
            land_most: 1.3,
            home_custom: 25.0,
            market_custom: 18.0,
            city_custom: 63.0,
            shared_custom: 0.5,
            custom_most: 1.5,
            healers: 0.021,
            teachers: 0.0315,
            work_a_house: 5.0,
            patients: 15.0,
            pupils: 10.0,
            hospital_patients: 0.5,
            market_opens: 10_000.0,
            market_keeps: 4_000.0,
            city_opens: 500_000.0,
            city_keeps: 200_000.0,
            raised_by_all: 0.01,
            raised_by_craftsmen: 0.05,
            empty_fall: 0.05,
            plots_by_the_road: 5.0,
            // (in the order of `Building::ALL`)
            plans: [
                plan(5.0, 20.0, Kind::RoadsideHouse),
                plan(4.0, 150.0, Kind::RoadsideHouse),
                plan(25.0, ONE, Kind::Village),
                plan(10.0, 100.0, Kind::Town),
                plan(8.0, 350.0, Kind::Village),
                plan(40.0, 1000.0, Kind::Village),
                plan(30.0, ONE, Kind::Village),
                plan(10.0, 240.0, Kind::Village),
                plan(5.0, 100.0, Kind::Town),
            ],
            wear: 0.0125,
            common_work: 0.02,
            wells_help: 0.1,
            drains_help: 0.2,
            hospital_helps: 0.1,
            mills_help: 0.03,
            uncrowded: 500.0,
            crowding_ills: 0.15,
            least_ill: 0.85,
            food_from_afar: 0.04,
            goods_from_afar: 0.04,
            road_helps: 0.5,
            people_from: [0, 1, 30, 200, 1_500, 15_000],
            earned_after: 4,
            lost_after: 20,
            lost_below: 2.0 / 3.0,
            enough: 0.8,
        }
    }
}
