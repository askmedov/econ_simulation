//! Every number of the rules. All are starting guesses to calibrate, except
//! where the design says they were measured.

use crate::building::{Building, BUILDINGS};
use crate::industry::{self, Found, Industry, INDUSTRIES};
use crate::kind::{Kind, KINDS};
use crate::land::{Country, Terrain, TERRAINS};
use crate::say::{Weights, SOURCES};
use crate::services::Held;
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

    // --- The country ---
    /// The share of places in the hills, and of the rest in forests; how many
    /// steps across a range of hills is, and from one river to the next; and
    /// whether the sea is in the east.
    pub hills: f32,
    pub forest: f32,
    pub range_across: f32,
    pub river_every: f32,
    pub coast: bool,
    /// What each kind of it gives a living to.
    pub country: [Country; TERRAINS],
    /// What is made for all of it.
    pub industries: [industry::Plan; INDUSTRIES],

    // --- Land ---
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
    /// Homes that need no street, and the share of homes there should be plots
    /// for beside those lived in.
    pub plots_by_the_road: f32,
    pub spare_plots: f32,

    // --- Other buildings ---
    pub plans: [Plan; BUILDINGS],
    /// The share of its cost a building wears by in a quarter.
    pub wear: f32,
    /// The share of grown people, and of craftsmen, who can be hired for it.
    pub hands: f32,
    pub craftsmen_for_hire: f32,

    // --- The purse ---
    /// The most that is levied on pay; and what the levy is held at everywhere,
    /// if it is (for a trial).
    pub levy_most: f32,
    pub levy_held: Option<f32>,
    /// Quarters in which a place means to have what it lacks, and quarters'
    /// upkeep it means to have in its purse.
    pub catches_up: f32,
    pub reserve: f32,
    /// How much the last quarter weighs in what people are thought to earn.
    pub remembers: f32,

    // --- What buildings do ---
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
    /// The share of all livings an industry must give for a place to be known
    /// for it. Such a place can be a town without a market others come to.
    pub known_from: f32,
    /// The people each kind takes.
    pub people_from: [u32; KINDS],
    /// Quarters it must have had the people and buildings of the next kind; and
    /// quarters with less than this share of its own until it is lost.
    pub earned_after: u8,
    pub lost_after: u8,
    pub lost_below: f32,
    /// How much of a building is enough for a kind that has to have it.
    pub enough: f32,

    pub governing: Governing,
    /// What is offered, who owns it and who pays.
    pub services: Providing,
    /// Crime, and how order is kept.
    pub policing: Policing,
}

/// Who has a say, what they weigh, and what people put up with.
#[derive(Clone, Debug)]
pub struct Governing {
    /// Whether there are councils at all. Without, the levy and what is built
    /// follow a fixed rule: upkeep, then the greatest lack.
    pub councils: bool,
    /// How much each source of a say counts (see `Source`).
    pub weights: Weights,

    // --- Where a say comes from ---
    /// Up to so many can meet and be heard. How strong their meeting is then,
    /// and how strong where somebody rules alone.
    pub can_meet: f32,
    pub meets: f32,
    pub meets_if_ruled: f32,
    /// Farthings that a hundredth of a piece of goods counts for as wealth.
    pub goods_worth: f32,
    /// How strong learning is, for every doubling beyond 25 people.
    pub writes: f32,
    /// How strong families can become, and after how many years sat by all
    /// together they are half that; the share of it that children have from
    /// their parents; and how fast it fades, in a year.
    pub families: f32,
    pub families_from: f32,
    pub from_parents: f32,
    pub families_fade: f32,
    /// How strong guards are against their share of the grown, and the most.
    pub armed: f32,
    pub armed_most: f32,
    /// A few are fewer than this share (and two more).
    pub few: f32,
    /// Years until it is called something else.
    pub called_after: u8,

    // --- Who sits ---
    /// Seats in each kind, and the years they are for; from what age, and after how many quarters in the
    /// place, one may sit; and how ambitious and attached together one must be
    /// (each from 0 to 1) to think of it at all. Nobody with more than this
    /// share of the say is left out.
    pub seats: [usize; KINDS],
    pub sits_for: i32,
    pub sits_from: i32,
    pub sits_after: i32,
    pub would_rather_not: f32,
    pub cannot_be_left_out: f32,

    // --- What they decide ---
    /// The most they levy.
    pub levy_most: f32,
    /// How far out somebody unschooled can be in what a building will bring,
    /// and how many quarters of school it takes to know.
    pub misjudges: f32,
    pub schooled: f32,
    /// What it offers each, from 0 to 1, to have homes to be had, a healer's
    /// house and a school. (The agents can't tell.)
    pub worth_of_homes: f32,
    pub worth_of_healer: f32,
    pub worth_of_school: f32,
    /// What it is worth to have e times one's pay to spend on oneself; and by
    /// how much of all pay at most that grows in a year.
    pub comfort: f32,
    pub court_grows: f32,
    /// How much a council dreads what a levy does to people, how much more
    /// where they already have a grievance or have risen lately, and how guards
    /// calm it.
    pub dread: f32,
    pub dread_grows: f32,
    pub guards_calm: f32,
    /// Workers' quarters that a guard's arms and keep take in a quarter.
    pub guard_costs: f32,
    /// The share of what is spent on themselves that is made in the place.
    pub made_here: f32,

    // --- Guards and who leads them ---
    /// From how many guards on somebody leads them, and the part of all the say
    /// they need to have with them to dare to rule.
    pub led_from: u32,
    pub enough_to_rule: f32,
    /// How ambitious and daring one must be to keep the guards, from 0 to 1,
    /// and how much that varies with the day; the share of the grown a ruler
    /// keeps as guards; and from what age a child can rule after them.
    pub bold_from: f32,
    pub boldness_varies: f32,
    pub ruler_keeps: f32,
    pub rules_from: i32,

    // --- Having had enough ---
    /// How a grievance turns into anger, and how much of it a levy rouses that
    /// is all given back, and the hardest punishment.
    pub anger: f32,
    pub levy_alone: f32,
    pub hard_rouses: f32,
    /// How much guards are feared; the share of the grown who have to rise
    /// where there are none; and how many a guard is worth.
    pub fear_of_guards: f32,
    pub rise_from: f32,
    pub worth_of_a_guard: f32,
    /// For how many years those who were thrown out can't sit again; what is
    /// left to other families of their standing; and how fast a rising is
    /// forgotten, in a year.
    pub out_for: i32,
    pub keeps_after_rising: f32,
    pub risen_fades: f32,
}

impl Default for Governing {
    fn default() -> Governing {
        Governing {
            councils: true,
            weights: [1.0; SOURCES],
            can_meet: 60.0,
            meets: 0.7,
            meets_if_ruled: 0.35,
            goods_worth: 0.12,
            writes: 0.04,
            families: 0.8,
            families_from: 60.0,
            from_parents: 0.5,
            families_fade: 0.03,
            armed: 30.0,
            armed_most: 3.0,
            few: 0.05,
            called_after: 5,
            seats: [0, 0, 1, 5, 12, 24],
            sits_for: 3,
            sits_from: 25,
            sits_after: 20,
            would_rather_not: 1.0,
            cannot_be_left_out: 0.2,
            levy_most: 0.1,
            misjudges: 0.3,
            schooled: 16.0,
            worth_of_homes: 0.0137,
            worth_of_healer: 0.001,
            worth_of_school: 0.001,
            comfort: 0.02,
            court_grows: 0.01,
            dread: 0.4,
            dread_grows: 10.0,
            guards_calm: 20.0,
            guard_costs: 0.5,
            made_here: 0.5,
            led_from: 5,
            enough_to_rule: 0.45,
            bold_from: 0.65,
            boldness_varies: 0.4,
            ruler_keeps: 0.04,
            rules_from: 18,
            anger: 4.0,
            levy_alone: 0.3,
            hard_rouses: 0.2,
            fear_of_guards: 3.0,
            rise_from: 0.15,
            worth_of_a_guard: 6.0,
            out_for: 20,
            keeps_after_rising: 0.2,
            risen_fades: 0.05,
        }
    }
}

/// What is offered, who owns it and who pays for it. Starting guesses, all of
/// them.
#[derive(Clone, Debug, PartialEq)]
pub struct Providing {
    /// Whether everything is held public or private (for a trial).
    pub held: Option<Held>,

    // --- Owners ---
    /// What one expects to get of what something cost in a quarter, beside its
    /// upkeep; and the workers' quarters that one pays for at a time. (So a mill
    /// has more owners than a healer's house.)
    pub returns: f32,
    pub a_part: f32,
    /// The most farthings that a healer's house adds to what a healer asks, and
    /// a school to what a teacher does.
    pub house_asks: f32,
    pub school_asks: f32,
    /// How often somebody sees a healer in a quarter, and the share of people
    /// who go to school, as they are said to be elsewhere.
    pub visits: f32,
    pub pupils: f32,

    // --- What those who have a say want ---
    /// Of what the purse pays out on fees and food, so much more goes to clerks,
    /// and astray.
    pub astray: f32,
    /// The most owners may ask where there is a cap, in times what keeps a
    /// building up and brings the usual return.
    pub cap: f32,
    /// How many times better something must be than what they are used to.
    pub habit: f32,
    /// What healing and schooling are worth to those who go without them because
    /// of the price, against what the others pay for theirs.
    pub go_without: [f32; 2],
    /// By how much a share that the purse pays can change in a year.
    pub changes: f32,
    /// The share of all pay that the most attached would give for the hungry.
    pub gives: f32,

    // --- The granary ---
    /// The most that is laid in, in quarters' food for everybody, and how many
    /// quarters it takes.
    pub store_most: f32,
    pub fills_in: f32,
    /// The share of it that spoils in a quarter.
    pub spoils: f32,
    /// Food is laid in as long as it costs less than so many times the usual,
    /// and sold from so many times on: this share of what is left, each quarter.
    pub buys_below: f32,
    pub opens_from: f32,
    pub sells: f32,
    /// How much dearer than usual people think food is on average, at the
    /// founding, and at least (from what their elders told them); how fast they
    /// forget; and how much what they think usual changes in a quarter.
    pub dear_at_first: f32,
    pub told: f32,
    pub forgets: f32,
    pub gets_used_to: f32,
    /// For how many quarters food is dear when it is, and how much more coins
    /// are worth then.
    pub dear_for: f32,
    pub in_need: f32,
}

impl Default for Providing {
    fn default() -> Providing {
        Providing {
            held: None,
            returns: 0.025,
            a_part: 5.0,
            house_asks: 6.0,
            school_asks: 40.0,
            visits: 0.08,
            pupils: 0.0035,
            astray: 0.15,
            cap: 1.1,
            habit: 1.25,
            go_without: [0.05, 0.5],
            changes: 0.25,
            gives: 0.01,
            store_most: 1.0,
            fills_in: 20.0,
            spoils: 0.02,
            buys_below: 1.1,
            opens_from: 1.25,
            sells: 1.0 / 3.0,
            dear_at_first: 0.05,
            told: 0.03,
            forgets: 0.0125,
            gets_used_to: 0.01,
            dear_for: 6.0,
            in_need: 2.5,
        }
    }
}

/// Crime, and how order is kept. Starting guesses, all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Policing {
    /// Whether anybody turns to crime.
    pub crime: bool,

    // --- Who is caught ---
    /// The chance in a quarter that a thief is caught where a few people all
    /// know each other, how many people there are where it is half that, and how
    /// fast they stop telling as they resent how they are governed.
    pub known: f32,
    pub known_to: f32,
    pub keep_quiet: f32,
    /// The most guards can catch in a quarter of those who do wrong in their
    /// place, and the share of the grown as guards that gets most of the way
    /// there.
    pub guards_catch: f32,
    pub guards_from: f32,
    /// How sure many guards are to drive off a band, and the chance each of it
    /// then has of being caught; and otherwise.
    pub guards_help: f32,
    pub caught_if_driven_off: f32,
    pub caught_anyway: f32,

    // --- What is done to them ---
    /// How hard punishment is, from 0 to 1, if it is held; how much that can
    /// change in a year; and for how many years people are banished.
    pub held: Option<f32>,
    pub changes: f32,
    pub banished_for: i32,

    // --- What those who have a say want ---
    /// The share of the grown as guards that halves what crime costs, as far as
    /// a council can tell, and the most they would have.
    pub guards_halve: f32,
    pub guards_most: f32,
    /// Against a hard hand: how much one minds that it could be one of theirs,
    /// and the dread of what it does to people. For it: how much of what crime
    /// costs it is thought to save, and what it is worth to those who have much
    /// to lose when people rise. (All as if it were a levy.)
    pub one_of_ours: f32,
    pub dread: f32,
    pub hard_helps: f32,
    pub holds_on: f32,

    // --- Robbers ---
    /// The most that band together; the chance that they strike in a quarter,
    /// and how far from the market they meet at.
    pub band_most: usize,
    pub strikes: f32,
    pub reach: f32,
    /// How many homes each takes from, and the share of the coins there; and how
    /// many people each kills.
    pub homes_each: f32,
    pub takes: f32,
    pub each_kills: f32,
    /// What those who have never heard of any think robbery brings in a
    /// quarter, in farthings, and the chance of being caught at it away from
    /// home; and how fast what is said of it is forgotten.
    pub hoped_for: f32,
    pub hoped_caught: f32,
    pub forgets: f32,

    // --- Who turns to it (`tempted`, a stand-in) ---
    /// From how much on people have had enough to think of it, from 0 to 1; and
    /// how much satisfaction a change has to bring to be made.
    pub had_enough: f32,
    pub threshold: f32,
    /// How much conscience holds them back, and the fear of certain death. For
    /// stealing: how small a step it is, and for how many quarters' food for
    /// one it is done.
    pub conscience: f32,
    pub fears: f32,
    pub small_step: f32,
    pub steals: f32,
}

impl Default for Policing {
    fn default() -> Policing {
        Policing {
            crime: true,
            known: 0.5,
            known_to: 300.0,
            keep_quiet: 4.0,
            guards_catch: 0.5,
            guards_from: 0.015,
            guards_help: 0.9,
            caught_if_driven_off: 0.3,
            caught_anyway: 0.07,
            held: None,
            changes: 0.2,
            banished_for: 10,
            guards_halve: 0.02,
            guards_most: 0.05,
            one_of_ours: 0.01,
            dread: 0.05,
            hard_helps: 0.5,
            holds_on: 0.2,
            band_most: 12,
            strikes: 0.5,
            reach: 6.0,
            homes_each: 2.0,
            takes: 0.3,
            each_kills: 0.1,
            hoped_for: 600.0,
            hoped_caught: 0.005,
            forgets: 0.05,
            had_enough: 0.12,
            threshold: 0.036,
            conscience: 0.008,
            fears: 1.0,
            small_step: 0.3,
            steals: 1.0,
        }
    }
}

impl Settings {
    pub fn plan(&self, what: Building) -> &Plan {
        &self.plans[what as usize]
    }

    pub fn industry(&self, which: Industry) -> &industry::Plan {
        &self.industries[which as usize]
    }
}

impl Default for Settings {
    fn default() -> Settings {
        let plan = |cost, serves, from| Plan { cost, serves, from };
        const ONE: f32 = f32::INFINITY;
        let mined = |feeds, share, lasts| industry::Plan {
            feeds,
            found: Some(Found { terrains: &[Terrain::Hills], share, patch: 8.0, richest: 5.0, lasts, spread: 4.0 }),
        };
        let made_at = |feeds, terrains, share| industry::Plan {
            feeds,
            found: Some(Found { terrains, share, patch: 4.0, richest: 3.0, lasts: f32::INFINITY, spread: 1.0 }),
        };
        Settings {
            founding: Founding { village: (10, 890), town: 2500, town_every: 25, ..Founding::default() },
            hills: 0.2,
            forest: 0.15,
            range_across: 14.0,
            river_every: 25.0,
            coast: true,
            // (in the order of `Terrain::ALL`)
            country: [
                Country { fields: 0.78, sheep: 0.03, fishing: 0.0, woods: 0.075, size: 1.0 },
                Country { fields: 0.88, sheep: 0.04, fishing: 0.0, woods: 0.06, size: 1.3 },
                Country { fields: 0.50, sheep: 0.24, fishing: 0.0, woods: 0.07, size: 0.6 },
                Country { fields: 0.60, sheep: 0.04, fishing: 0.0, woods: 0.20, size: 0.7 },
                Country { fields: 0.66, sheep: 0.03, fishing: 0.14, woods: 0.06, size: 0.9 },
            ],
            // (in the order of `Industry::ALL`)
            industries: [
                mined(600.0, 0.1, 10_000.0),
                mined(1200.0, 0.05, 10_000.0),
                // (the older engine's `easy_coal`, under a village of 60 plots)
                mined(800.0, 0.1, 20_000.0),
                made_at(400.0, &[Terrain::Plain, Terrain::Valley, Terrain::Coast], 0.01),
                made_at(500.0, &[Terrain::Plain, Terrain::Valley], 0.05),
                industry::Plan { feeds: 75.0, found: None },
            ],
            fields_most: 400.0,
            uneven: 0.25,
            crowded_land: 0.4,
            land_most: 1.3,
            home_custom: 25.0,
            market_custom: 22.0,
            city_custom: 63.0,
            shared_custom: 0.5,
            custom_most: 1.25,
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
            spare_plots: 0.05,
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
            hands: 0.02,
            craftsmen_for_hire: 0.2,
            levy_most: 0.05,
            levy_held: None,
            catches_up: 20.0,
            reserve: 4.0,
            remembers: 0.25,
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
            known_from: 0.1,
            people_from: [0, 1, 30, 200, 1_500, 15_000],
            earned_after: 4,
            lost_after: 20,
            lost_below: 2.0 / 3.0,
            enough: 0.8,
            governing: Governing::default(),
            services: Providing::default(),
            policing: Policing::default(),
        }
    }
}
