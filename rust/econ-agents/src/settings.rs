//! Every number of the rules, and the tables worked out from them.

use crate::person::{OFFICES, TRADES};

/// Ages have a table entry each year up to this one, which stands for all
/// beyond it.
pub const OLDEST: usize = 127;
pub type ByAge = [f32; OLDEST + 1];

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    // --- Ages, births and deaths ---
    /// From this age (in years) people work, and will decide for themselves.
    pub grown: i32,
    /// (from age, yearly chance of dying), in ordinary conditions. As in the
    /// village model (`DemographyConfig` in econ_sim/config.py): a village
    /// before modern medicine, where half the children die before five.
    pub deaths: Vec<(i32, f32)>,
    /// (from age, yearly chance that a married woman in good health has a
    /// child). Also as in the village model.
    pub births: Vec<(i32, f32)>,
    /// A married woman has no children at or below the first health, and as
    /// many as she might from the second up.
    pub fertile_health: (f32, f32),

    // --- Health ---
    /// (age, health of those who eat well and aren't ill), a straight line
    /// between.
    pub sound_health: Vec<(i32, f32)>,
    /// Those who get this share of the food they need or less waste away.
    pub starving: f32,
    /// Health lost, as a share, by those with no fire at all.
    pub cold: f32,
    /// Each quarter health goes this share of the way to where food, warmth
    /// and age put it.
    pub mending: f32,
    /// The chance of falling ill in a quarter for the sound, when no more
    /// illness is about than usual; those in health 0 fall ill twice as
    /// often.
    pub illness: f32,
    /// The share of their health an illness costs.
    pub illness_takes: f32,
    /// The chance of dying is the table's times frailty: `base`, plus `slope`
    /// times the share by which health is below a sound person's of that age, plus
    /// `steep` times that squared. `base` is set so that in ordinary
    /// conditions people die as the table says.
    pub frailty_base: f32,
    pub frailty_slope: f32,
    pub frailty_steep: f32,

    // --- Work, food and spending ---
    /// A beginner does this share of a practised worker's work, and has
    /// learned the trade after so many quarters.
    pub beginner: f32,
    pub learning_quarters: f32,
    /// The share of a sound worker's work that health 0 would leave.
    pub work_when_ill: f32,
    /// The share of their days people usually rest: pay is for a quarter's
    /// work with so much rest in it. (Around 1300 Sundays and holy days came to
    /// a quarter of the year or more.)
    pub usual_rest: f32,
    /// From this age children help in their mother's or father's trade; by the
    /// time they are grown it comes to this share of a practised worker's work.
    pub helps_from: i32,
    pub helps: f32,

    // --- School and apprenticeship ---
    /// Children may go to school from this age, and be apprenticed from this.
    pub study_from: i32,
    pub apprentice_from: i32,
    /// People think of this many quarters' school at a time.
    pub course: f32,
    /// The share of their days it takes a grown person.
    pub study_time: f32,
    /// Children learn all they are taught. For grown people the share falls to
    /// the second number by the age of the first.
    pub learns_less: (f32, f32),
    /// After so many quarters taught one reads.
    pub reads_after: u8,
    /// How much more work of each trade those do who have been taught for
    /// long.
    pub schooling_does: [f32; TRADES],
    /// How much the pay a child will have once grown weighs, against pay now.
    pub childs_future: f32,
    /// How likely those who don't read think it that reading would get them
    /// into a learned trade.
    pub hope: f32,
    /// How big a step going to school is, against a change of trade.
    pub step_study: f32,
    /// A baby eats this share of a grown person's food, more each year until
    /// `full_ration_age`.
    pub baby_ration: f32,
    pub full_ration_age: f32,
    /// One part in so many of a food store spoils each quarter.
    pub spoils_one_in: u32,
    /// Those who can afford it keep this many quarters of food in store.
    pub food_kept: f32,
    /// Homes spend this share of what they hold beyond what they would keep on
    /// goods, and one part in so many of their goods wears out each quarter.
    pub spent_beyond: f32,
    pub goods_wear_one_in: u32,

    // --- Satisfaction ---
    /// Of food and warmth, the share that is warmth.
    pub warmth_counts: f32,
    /// Security is quarters / (quarters + this), of the quarters they could
    /// live on what they hold.
    pub half_secure: f32,
    /// The family part: for those alone, for the married (and for children),
    /// and what children add (half of it for two). Being single begins to
    /// matter from the first age of `alone_from`, and does in full from the
    /// second.
    pub alone: f32,
    pub married: f32,
    pub children_add: f32,
    pub alone_from: (f32, f32),
    /// What fresh grief takes from the family part; the share of grief left
    /// after a quarter; how much of it the death of a grown child, brother's
    /// home or parent brings, against a spouse's or a small child's.
    pub grief_takes: f32,
    pub grief_left: f32,
    pub grief_apart: f32,
    pub standing: Standing,
    /// Years taught that count for half of what schooling can.
    pub half_schooled: f32,
    /// What people are used to goes this share of the way to what they have
    /// each quarter: up in about a year, down in about three.
    pub used_up: f32,
    pub used_down: f32,
    /// The rest part is rest / (rest + this), of the share of their days they
    /// rest.
    pub half_rested: f32,
    /// How much security, family, standing and rest weigh, before traits;
    /// thrift adds up to 1 to security and ambition up to 1 to standing.
    pub weights: [f32; 4],

    // --- Children ---
    /// A child's traits lie within this of its parents' average. (Averaging
    /// alone would make people more alike with every generation; this much
    /// chance makes up for it.)
    pub traits_differ: f32,

    // --- Deciding ---
    /// How many quarters ahead the least and the most patient look.
    pub look_ahead: (f32, f32),
    /// What a middling person's urge must pass for a big change, in points of
    /// satisfaction. The most decisive need `decisive` times less, the most
    /// hesitant that many times more.
    pub threshold: f32,
    pub decisive: f32,
    /// How big a step the small choices are, against a change of trade.
    pub step_saving: f32,
    pub step_healer: f32,
    /// The share of an urge left after a quarter, and of that when something
    /// else comes to mind.
    pub urge_left: f32,
    pub urge_carried: f32,
    /// How much better or worse a change can look from one day to the next.
    pub chance: f32,
    /// What the unknown in a new trade takes off it, for the most cautious.
    pub unknown: f32,
    /// After changing trade nobody thinks of another for so many quarters.
    pub pause: i32,
    /// Quarters' living a person would save more or less in one step, and the
    /// most they would keep.
    pub keeps_step: f32,
    pub keeps_most: f32,
    /// The share of their days a person would rest more or less in one step,
    /// the least and the most they would, and how big a step it is.
    pub rest_step: f32,
    pub rest_within: (f32, f32),
    pub step_rest: f32,
    /// How big a step moving is, against a change of trade.
    pub step_moving: f32,
    /// What leaving a place costs the most attached once they are rooted there
    /// (after so many quarters), in points of satisfaction.
    pub leaving: f32,
    pub rooted: f32,
    /// What the unknown in a place far off takes off it, for the most
    /// cautious, and how many steps away it is half as much.
    pub unknown_place: f32,
    pub half_unknown: f32,
    /// Farthings a head for a journey, for each step on the map and at most.
    pub journey: f32,
    pub journey_most: f32,
    /// Newcomers take up another trade than their own if it pays them so many
    /// times as much from the start.
    pub worth_beginning: f32,
    /// Where couples find no home, the share of what marrying would give them
    /// that the single expect of a place that has some. (They would have to
    /// find somebody there first.)
    pub marry_elsewhere: f32,
    /// A wife or husband objects to moving if it would lose them more than
    /// this share of what they need to see to act themselves.
    pub objects: f32,
    // --- Marrying and having children ---
    /// Nobody marries before this age (in years).
    pub marries_from: i32,
    /// How big a step marrying is, against a change of trade.
    pub step_marrying: f32,
    /// How many of the single, nearest to the age they look for, one may meet.
    pub circle: usize,
    /// A husband older than his wife by this many years suits both best; each
    /// year more or less takes this much off.
    pub he_is_older: f32,
    pub years_apart: f32,
    /// Few look for somebody new late in life: each year of their own age
    /// past the first takes the second off.
    pub late: (f32, f32),
    /// How much better or worse than the next one may like somebody.
    pub liking: f32,
    /// Farthings a new couple need to set up a home.
    pub setting_up: i64,
    /// Quarters' living they need besides, to begin with.
    pub start_with: f32,
    /// How big a step having a child is; and how often holding back from it
    /// works.
    pub step_child: f32,
    pub holding_back_works: f32,

    // --- Being governed, and governing ---
    /// By office (none, council, guard, captain, ruler): the share of their
    /// days it takes (half of those people usually work, for all but the council),
    /// and what it adds to standing.
    pub office_takes: [f32; OFFICES],
    pub office_stands: [f32; OFFICES],
    /// What leaving a place costs those who hold an office there, besides that.
    /// (Days lost make them poorer, which alone would drive them out.)
    pub office_keeps: f32,
    /// How much grievance a quarter brings for each whole of their pay that is
    /// taken, to people with plenty put by. To those with nothing put by it
    /// brings `grieves_poor` times as much again, to the starving
    /// `grieves_hungry` times, and so many times as much for each whole by which
    /// security and standing are below what they are used to.
    pub grieves: f32,
    pub grieves_poor: f32,
    pub grieves_hungry: f32,
    pub grieves_fallen: f32,
    /// Those who hold an office feel this share of it.
    pub grieves_in_office: f32,
    /// Who robs others: nobody who has had enough by less than this
    /// (`Person::had_enough`), or is younger or older.
    pub robs_above: f32,
    pub robs_from: (i32, i32),
    /// What conscience takes off it, and how big a step it is.
    pub conscience: f32,
    pub step_robbing: f32,
    /// The share of a grievance left after a quarter.
    pub grievance_left: f32,
    /// What the greatest grievance adds to the gain in moving to where nothing
    /// is taken. (Where as much is taken as here, it adds nothing.)
    pub grievance_drives: f32,
    /// Farthings held a head and goods owned in an ordinary home, to judge
    /// standing by where neighbours are to be left out (`Prospects`).
    pub ordinary: (f32, f32),

    // --- News, and the healer ---
    /// How far, each quarter, what people think a trade pays goes toward what
    /// it does.
    pub hears: f32,
    /// A healer makes good this share of the health that is missing.
    pub healer_mends: f32,
}

/// What standing is made of: what they hold and the goods they own, each
/// against the neighbours', what their trade pays, and schooling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub held: f32,
    pub goods: f32,
    pub trade: f32,
    pub schooling: f32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            grown: 14,
            deaths: vec![
                (0, 0.28),
                (1, 0.07),
                (5, 0.02),
                (10, 0.01),
                (15, 0.012),
                (25, 0.016),
                (40, 0.022),
                (50, 0.035),
                (60, 0.07),
                (70, 0.14),
                (80, 0.3),
            ],
            births: vec![(0, 0.0), (15, 0.30), (20, 0.36), (25, 0.33), (30, 0.28), (35, 0.22), (40, 0.11), (46, 0.0)],
            fertile_health: (0.45, 0.8),
            sound_health: vec![(0, 1.0), (20, 1.0), (40, 0.93), (60, 0.77), (80, 0.5), (100, 0.3)],
            starving: 0.3,
            cold: 0.25,
            mending: 0.5,
            illness: 0.06,
            illness_takes: 0.35,
            frailty_base: 0.71,
            frailty_slope: 3.0,
            frailty_steep: 20.0,
            beginner: 0.6,
            learning_quarters: 6.0,
            work_when_ill: 0.4,
            usual_rest: 0.3,
            helps_from: 7,
            helps: 0.3,
            study_from: 7,
            apprentice_from: 12,
            course: 8.0,
            study_time: 0.3,
            learns_less: (40.0, 0.3),
            reads_after: 8,
            schooling_does: [0.0, 0.0, 0.1, 0.25, 0.25, 0.1, 0.1, 0.0],
            childs_future: 1.0,
            hope: 0.05,
            step_study: 1.25,
            baby_ration: 0.3,
            full_ration_age: 16.0,
            spoils_one_in: 12,
            food_kept: 1.0,
            spent_beyond: 0.5,
            goods_wear_one_in: 12,
            warmth_counts: 0.25,
            half_secure: 2.0,
            alone: 0.25,
            married: 0.6,
            children_add: 0.4,
            alone_from: (17.0, 34.0),
            grief_takes: 0.4,
            grief_left: 0.8,
            grief_apart: 0.5,
            standing: Standing { held: 0.2, goods: 0.4, trade: 0.25, schooling: 0.15 },
            half_schooled: 4.0,
            used_up: 0.22,
            used_down: 0.08,
            half_rested: 0.3,
            weights: [0.5, 0.8, 0.4, 0.3],
            traits_differ: 0.35,
            look_ahead: (2.0, 16.0),
            threshold: 0.036,
            decisive: 2.4,
            step_saving: 0.1,
            step_healer: 0.2,
            urge_left: 0.7,
            urge_carried: 0.5,
            chance: 0.0045,
            unknown: 0.018,
            pause: 2,
            keeps_step: 1.0,
            keeps_most: 24.0,
            rest_step: 0.04,
            rest_within: (0.05, 0.7),
            step_rest: 0.1,
            step_moving: 1.5,
            leaving: 0.027,
            rooted: 40.0,
            unknown_place: 0.027,
            half_unknown: 5.0,
            journey: 8.0,
            journey_most: 120.0,
            worth_beginning: 1.1,
            marry_elsewhere: 0.75,
            objects: 0.25,
            marries_from: 15,
            step_marrying: 1.5,
            circle: 24,
            he_is_older: 4.0,
            years_apart: 0.0054,
            late: (45.0, 0.0036),
            liking: 0.018,
            setting_up: 200,
            start_with: 1.0,
            step_child: 0.1,
            holding_back_works: 0.75,
            office_takes: [0.0, 0.1, 0.35, 0.35, 0.35],
            office_stands: [0.0, 0.15, 0.05, 0.2, 0.3],
            office_keeps: 0.05,
            grieves: 0.22,
            grieves_poor: 10.0,
            grieves_hungry: 10.0,
            grieves_fallen: 10.0,
            grieves_in_office: 0.3,
            robs_above: 0.12,
            robs_from: (16, 49),
            conscience: 0.008,
            step_robbing: 0.2,
            grievance_left: 0.75,
            grievance_drives: 0.03,
            ordinary: (600.0, 60.0),
            hears: 0.4,
            healer_mends: 0.5,
        }
    }
}

impl Settings {
    /// The share of a practised worker's work a beginner does on average, over
    /// as long as somebody of middling patience looks ahead.
    pub(crate) fn beginner_earns(&self) -> f32 {
        let ahead = (self.look_ahead.0 + self.look_ahead.1) / 2.0;
        1.0 - (1.0 - self.beginner) * 0.5 * (self.learning_quarters / ahead).min(1.0)
    }
}

/// The chance in a quarter that gives `yearly` over four.
fn quarterly(yearly: f32) -> f32 {
    (1.0 - (1.0 - yearly as f64).powf(0.25)) as f32
}

/// The entry in force at `age` of a table of (from age, value).
fn from_age(table: &[(i32, f32)], age: i32) -> f32 {
    table.iter().rev().find(|(from, _)| *from <= age).map_or(0.0, |&(_, value)| value)
}

/// The value at `age` on the straight lines between a table's points.
fn between(table: &[(i32, f32)], age: i32) -> f32 {
    let after = table.partition_point(|(at, _)| *at <= age);
    match (after.checked_sub(1).map(|i| table[i]), table.get(after)) {
        (Some((a, x)), Some(&(b, y))) => x + (y - x) * (age - a) as f32 / (b - a) as f32,
        (Some((_, x)), None) => x,
        (None, Some(&(_, y))) => y,
        (None, None) => 0.0,
    }
}

/// The settings by year of age, as the quarter's rules look them up.
#[derive(Clone, Debug)]
pub struct Tables {
    /// Chances in a quarter.
    pub death: ByAge,
    pub birth: ByAge,
    pub sound_health: ByAge,
    /// What an urge must pass for a big change, by decisiveness in 255ths.
    pub threshold: [f32; 256],
    /// By office (padded, so that any number is in the table).
    pub office_takes: [f32; 8],
    pub office_stands: [f32; 8],
    /// The age, in quarters, from which no woman has children.
    pub past_children: f32,
}

impl Tables {
    pub fn new(settings: &Settings) -> Tables {
        let by_office = |of: &[f32; OFFICES]| std::array::from_fn(|office| of.get(office).copied().unwrap_or(0.0));
        let by_age = |value: &dyn Fn(i32) -> f32| std::array::from_fn(|age| value(age as i32));
        Tables {
            death: by_age(&|age| quarterly(from_age(&settings.deaths, age))),
            birth: by_age(&|age| quarterly(from_age(&settings.births, age))),
            sound_health: by_age(&|age| between(&settings.sound_health, age)),
            threshold: std::array::from_fn(|d| {
                settings.threshold * settings.decisive.powf(1.0 - 2.0 * d as f32 / 255.0)
            }),
            office_takes: by_office(&settings.office_takes),
            office_stands: by_office(&settings.office_stands),
            past_children: (0..=OLDEST as i32)
                .rfind(|&age| from_age(&settings.births, age) > 0.0)
                .map_or(0, |age| age + 1) as f32
                * 4.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_give_each_age_its_own_chance() {
        let settings = Settings::default();
        let tables = Tables::new(&settings);
        let yearly = |x: f32| 1.0 - (1.0 - x).powi(4);
        assert!((yearly(tables.death[0]) - 0.28).abs() < 1e-5);
        assert!((yearly(tables.death[4]) - 0.07).abs() < 1e-5);
        assert!((yearly(tables.death[OLDEST]) - 0.3).abs() < 1e-5);
        assert_eq!(tables.birth[14], 0.0);
        assert!((yearly(tables.birth[45]) - 0.11).abs() < 1e-5);
        assert_eq!((tables.birth[46], tables.past_children), (0.0, 46.0 * 4.0));
        assert!((tables.sound_health[30] - 0.965).abs() < 1e-5);
        assert_eq!(tables.sound_health[OLDEST], 0.3);
    }
}
