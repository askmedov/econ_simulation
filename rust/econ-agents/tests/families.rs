//! How people marry and have children: what must come out of each choosing for
//! themselves, and couples agreeing.

use econ_agents::founding::Founding;
use econ_agents::person::{Person, NOBODY};
use econ_agents::{Answer, Conditions, Country, Settings, StandIn, Totals};
use std::collections::{HashMap, HashSet};

fn found_with(people: usize, settings: Settings) -> Country {
    Country::found(people, &Founding::default(), settings, &Conditions::default(), 1, 4)
}

/// Room for as many homes as anybody wants.
fn roomy() -> StandIn {
    StandIn { room: 4.0, ..StandIn::default() }
}

fn live(country: &mut Country, around: &StandIn, quarters: usize) -> Vec<Totals> {
    (0..quarters)
        .map(|_| {
            let conditions = around.for_all(country);
            country.live_a_quarter(&conditions)
        })
        .collect()
}

fn everybody(country: &Country) -> impl Iterator<Item = &Person> {
    country.places.iter().flat_map(|p| &p.people)
}

fn answers(country: &Country, of: fn(&Answer) -> u32) -> u32 {
    country.answers.iter().map(of).sum()
}

/// Wife and husband, as they were before the quarter in which they married.
struct Wedding {
    woman: Person,
    man: Person,
    quarter: i32,
}

impl Wedding {
    fn years(&self, p: &Person) -> f64 {
        p.age(self.quarter) as f64 / 4.0
    }
}

/// Lives on, and notes who marries whom.
fn weddings(country: &mut Country, around: &StandIn, quarters: usize) -> Vec<Wedding> {
    let mut seen = Vec::new();
    for _ in 0..quarters {
        let before: HashMap<u32, Person> = everybody(country).map(|p| (p.id, *p)).collect();
        let quarter = country.quarter;
        let totals = live(country, around, 1).remove(0);
        let was = seen.len();
        for p in everybody(country).filter(|p| p.female && p.spouse != NOBODY) {
            if before.get(&p.id).is_some_and(|was| was.spouse != p.spouse) {
                seen.push(Wedding { woman: before[&p.id], man: before[&p.spouse], quarter });
            }
        }
        assert_eq!((seen.len() - was) as u64, totals.weddings);
    }
    seen
}

fn middle(mut of: Vec<f64>) -> f64 {
    of.sort_by(f64::total_cmp);
    of[of.len() / 2]
}

/// How many of 1,000 people a year something happened to, over some quarters.
fn a_year(quarters: &[Totals], of: fn(&Totals) -> u64) -> f64 {
    let people = quarters.iter().map(|t| t.people).sum::<u64>() as f64;
    quarters.iter().map(of).sum::<u64>() as f64 * 4000.0 / people
}

#[test]
fn only_the_single_marry_who_are_old_enough_and_not_close_kin() {
    let mut country = found_with(30_000, Settings::default());
    let mut together = 0;
    for w in weddings(&mut country, &roomy(), 60) {
        let (a, b) = (&w.woman, &w.man);
        // (widowed in the same quarter, one may marry again in it)
        assert!(a.spouse != b.id && a.female && !b.female);
        assert!(w.years(a) >= 15.0 && w.years(b) >= 15.0);
        assert!(a.mother == NOBODY || a.mother != b.mother, "brother and sister");
        assert!(a.father == NOBODY || a.father != b.father, "brother and sister");
        assert!(a.id != b.mother && b.id != a.father, "parent and child");
        together += (a.home == b.home) as u32;
    }
    println!("{together} lived in the same home before");
}

#[test]
fn most_marry_in_their_twenties_or_soon_before_and_he_is_a_little_older() {
    let mut country = found_with(30_000, Settings::default());
    live(&mut country, &roomy(), 80);
    // (those a child lives with, or a wife or husband, have been married)
    let mut married = HashSet::new();
    let (mut her, mut his, mut older) = (vec![], vec![], vec![]);
    for _ in 0..40 {
        married.extend(everybody(&country).filter(|p| p.spouse != NOBODY || p.children > 0).map(|p| p.id));
        for w in weddings(&mut country, &roomy(), 1) {
            if !married.contains(&w.woman.id) {
                her.push(w.years(&w.woman));
            }
            if !married.contains(&w.man.id) {
                his.push(w.years(&w.man));
            }
            older.push(w.years(&w.man) - w.years(&w.woman));
        }
    }
    let (her, his, older) = (middle(her), middle(his), middle(older));
    let share = |from: i32, to: i32| {
        let of: Vec<_> = everybody(&country).filter(|p| (from..to).contains(&p.years(country.quarter))).collect();
        of.iter().filter(|p| p.spouse != NOBODY).count() as f64 / of.len() as f64
    };
    println!(
        "first married at {her} and {his}, he {older} older; married at 15-19 {:.2}, at 35-44 {:.2}",
        share(15, 20),
        share(35, 45)
    );
    assert!((18.0..23.0).contains(&her) && (21.0..27.0).contains(&his) && (1.0..6.0).contains(&older));
    assert!(share(15, 20) < 0.3 && share(35, 45) > 0.85);
}

#[test]
fn nobody_is_married_who_does_not_want_to_be() {
    // The decisive make up their mind at the least thing here, and those who
    // are not never do.
    let run = |women: u8| {
        let mut country = found_with(20_000, Settings { decisive: 1e6, ..Settings::default() });
        for p in country.places.iter_mut().flat_map(|p| &mut p.people) {
            p.decisiveness = if p.female { women } else { 255 };
        }
        let quarters = live(&mut country, &roomy(), 4);
        (quarters.iter().map(|t| t.weddings).sum::<u64>(), answers(&country, |a| a.turned_down))
    };
    let (willing, unwilling) = (run(255), run(0));
    println!("weddings and proposals turned down: {willing:?} if women are willing, {unwilling:?} if not");
    assert!(willing.0 > 100);
    assert!(unwilling.0 == 0 && unwilling.1 > 100);
}

#[test]
fn a_couple_needs_a_home_and_the_means_to_set_it_up() {
    let run = |room: f32, setting_up: i64| {
        let mut country = found_with(30_000, Settings { setting_up, ..Settings::default() });
        let (mut weddings, mut new, mut none) = (0, 0, 0);
        for _ in 0..12 {
            weddings += live(&mut country, &StandIn { room, ..StandIn::default() }, 1)[0].weddings;
            new += answers(&country, |a| a.new_homes);
            none += answers(&country, |a| a.no_home_to_marry);
        }
        println!("room {room}, {setting_up} farthings: {weddings} weddings, {new} new homes, {none} without one");
        (weddings, new, none)
    };
    let (usual, full, dear) = (run(4.0, 200), run(0.0, 200), run(4.0, 1_000_000));
    assert!(usual.1 > 0 && full.1 == 0 && dear.1 == 0);
    // Some have a home already, and take the other in.
    assert!(full.0 > 0 && full.0 < usual.0 && full.2 > usual.2);
    assert!(dear.0 < usual.0);
}

#[test]
fn when_food_is_dear_fewer_marry_and_have_children_and_they_make_up_for_it() {
    // (against the same years without it, since the young grow in number)
    let run = |dear: bool| {
        let mut country = found_with(60_000, Settings::default());
        live(&mut country, &StandIn::default(), 36);
        let mut around = StandIn::default();
        around.usual.food_price *= if dear { 3 } else { 1 };
        let year = live(&mut country, &around, 4);
        let after = live(&mut country, &StandIn::default(), 4);
        live(&mut country, &StandIn::default(), 16);
        let later = live(&mut country, &StandIn::default(), 8);
        [year, after, later].map(|quarters| [a_year(&quarters, |t| t.weddings), a_year(&quarters, |t| t.births)])
    };
    let (quiet, dear) = (run(false), run(true));
    println!("married and born in the dear year, the next, and five years on: {dear:.1?}, in quiet times {quiet:.1?}");
    let against = |year: usize, of: usize| dear[year][of] / quiet[year][of];
    assert!(against(0, 0) < 0.5 && against(0, 1) < 0.6);
    assert!(against(1, 0) > 1.2, "those who waited marry");
    assert!((against(2, 0) - 1.0).abs() < 0.25 && (against(2, 1) - 1.0).abs() < 0.15);
}

#[test]
fn after_a_great_dying_with_better_pay_the_survivors_marry_and_have_children() {
    let run = |dying: bool| {
        let mut country = found_with(60_000, Settings::default());
        live(&mut country, &StandIn::default(), 32);
        let mut around = StandIn::default();
        if dying {
            around.usual.illness = 12.0;
        }
        let died = a_year(&live(&mut country, &around, 4), |t| t.deaths);
        around.usual.illness = 1.0;
        if dying {
            around.usual.pay = around.usual.pay.map(|pay| pay * 1.5);
        }
        let quarters = live(&mut country, &around, 20);
        (died, a_year(&quarters[..8], |t| t.weddings), a_year(&quarters[4..], |t| t.births))
    };
    let (quiet, after) = (run(false), run(true));
    println!("died, married, born: {quiet:.1?} in quiet times, {after:.1?} with a great dying");
    assert!(after.0 > 120.0);
    assert!(after.1 > 1.3 * quiet.1 && after.2 > 1.05 * quiet.2);
}

#[test]
fn a_century_in_the_same_conditions_does_not_drift() {
    let mut country = found_with(40_000, Settings::default());
    // (the founding's families are made up, and take a while to be forgotten)
    live(&mut country, &StandIn::default(), 160);
    let halves = [live(&mut country, &StandIn::default(), 120), live(&mut country, &StandIn::default(), 120)];
    let average = |of: fn(&Totals) -> f64| halves.each_ref().map(|h| h.iter().map(of).sum::<f64>() / h.len() as f64);
    let people = average(|t| t.people as f64);
    let satisfied = average(Totals::average_satisfaction);
    let births = halves.each_ref().map(|h| a_year(h, |t| t.births));
    let deaths = halves.each_ref().map(|h| a_year(h, |t| t.deaths));
    println!("{people:.0?} people, satisfied {satisfied:.3?}, born {births:.1?}, died {deaths:.1?}");
    assert!((0.9..1.15).contains(&(people[1] / people[0])) && people[1] > 36_000.0 && people[1] < 60_000.0);
    assert!((satisfied[1] - satisfied[0]).abs() < 0.01);
    assert!(halves.iter().all(|h| (a_year(h, |t| t.births) / a_year(h, |t| t.deaths) - 1.0).abs() < 0.1));
}
