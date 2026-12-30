//! Every number of the rules, and the tables worked out from them.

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
    /// A baby eats this share of a grown person's food, more each year until
    /// `full_ration_age`.
    pub baby_ration: f32,
    pub full_ration_age: f32,
    /// One part in so many of a food store spoils each quarter.
    pub spoils_one_in: u32,
    /// Those who can afford it keep this many quarters of food in store.
    pub food_kept: f32,
    /// Homes keep coins for so many quarters' living, and spend this share of
    /// what they hold beyond it on goods. (For now: how much to save becomes
    /// each person's choice in step 2.)
    pub coins_kept: f32,
    pub spent_beyond: f32,

    // --- Satisfaction ---
    /// Of food and warmth, the share that is warmth.
    pub warmth_counts: f32,
    /// Security is quarters / (quarters + this), of the quarters they could
    /// live on what they hold.
    pub half_secure: f32,
    /// The family part: for those alone, for the married (and for children),
    /// and what children add (half of it for two).
    pub alone: f32,
    pub married: f32,
    pub children_add: f32,
    /// What fresh grief takes from the family part; the share of grief left
    /// after a quarter; how much of it the death of a grown child, brother's
    /// home or parent brings, against a spouse's or a small child's.
    pub grief_takes: f32,
    pub grief_left: f32,
    pub grief_apart: f32,
    /// What standing is made of: wealth and trade against the neighbours',
    /// and schooling.
    pub standing: (f32, f32, f32),
    /// Years taught that count for half of what schooling can.
    pub half_schooled: f32,
    /// What people are used to goes this share of the way to what they have
    /// each quarter: up in about a year, down in about three.
    pub used_up: f32,
    pub used_down: f32,
    /// How much security, family and standing weigh, before traits; thrift
    /// adds up to 1 to the first and ambition up to 1 to the last.
    pub weights: (f32, f32, f32),

    // --- Children ---
    /// A child's traits lie within this of its parents' average.
    pub traits_differ: f32,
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
            births: vec![(0, 0.0), (15, 0.26), (30, 0.234), (35, 0.195), (40, 0.104), (46, 0.0)],
            fertile_health: (0.45, 0.8),
            sound_health: vec![(0, 1.0), (20, 1.0), (40, 0.93), (60, 0.77), (80, 0.5), (100, 0.3)],
            starving: 0.3,
            cold: 0.25,
            mending: 0.5,
            illness: 0.06,
            illness_takes: 0.35,
            frailty_base: 0.64,
            frailty_slope: 3.0,
            frailty_steep: 20.0,
            beginner: 0.6,
            learning_quarters: 6.0,
            work_when_ill: 0.4,
            baby_ration: 0.3,
            full_ration_age: 16.0,
            spoils_one_in: 12,
            food_kept: 1.0,
            coins_kept: 4.0,
            spent_beyond: 0.5,
            warmth_counts: 0.25,
            half_secure: 4.0,
            alone: 0.25,
            married: 0.6,
            children_add: 0.4,
            grief_takes: 0.4,
            grief_left: 0.8,
            grief_apart: 0.5,
            standing: (0.6, 0.25, 0.15),
            half_schooled: 4.0,
            used_up: 0.22,
            used_down: 0.08,
            weights: (0.5, 0.8, 0.4),
            traits_differ: 0.125,
        }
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
}

impl Tables {
    pub fn new(settings: &Settings) -> Tables {
        let by_age = |value: &dyn Fn(i32) -> f32| std::array::from_fn(|age| value(age as i32));
        Tables {
            death: by_age(&|age| quarterly(from_age(&settings.deaths, age))),
            birth: by_age(&|age| quarterly(from_age(&settings.births, age))),
            sound_health: by_age(&|age| between(&settings.sound_health, age)),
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
        assert!((yearly(tables.birth[45]) - 0.104).abs() < 1e-5);
        assert_eq!(tables.birth[46], 0.0);
        assert!((tables.sound_health[30] - 0.965).abs() < 1e-5);
        assert_eq!(tables.sound_health[OLDEST], 0.3);
    }
}
