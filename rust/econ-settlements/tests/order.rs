//! What must come out of crime, guards and punishment. Nothing says who robs, or
//! that a ruler is harsh.

use econ_agents::Script;
use econ_settlements::chronicle::What;
use econ_settlements::order::Tally;
use econ_settlements::payments::For;
use econ_settlements::{Kind, Rule, Settings, Settlement, World};

fn found(people: usize, seed: u64, change: impl Fn(&mut Settings)) -> World {
    let mut settings = Settings::default();
    change(&mut settings);
    World::found(people, settings, seed, 4)
}

fn live(world: &mut World, years: usize) {
    (0..years * 4).for_each(|_| _ = world.live_a_quarter());
}

fn grown(world: &World) -> f32 {
    world.country.places.iter().flat_map(|place| place.workers).sum::<u32>() as f32
}

fn all(world: &World, of: fn(&Settlement) -> u32) -> f32 {
    world.settlements.list.iter().map(of).sum::<u32>() as f32
}

const ROBBERS: fn(&Settlement) -> u32 = |x| x.order.robbers.len() as u32;
const THEFTS: fn(&Settlement) -> u32 = |x| x.order.tally.thefts;

#[test]
fn where_nobody_turns_to_crime_nobody_hires_guards_and_nobody_rules_alone() {
    let mut world = found(60_000, 1, |s| s.policing.crime = false);
    live(&mut world, 40);
    for x in &world.settlements.list {
        assert!(
            x.order.tally == Tally::default()
                && x.dues.list.iter().all(|due| !matches!(due.1, For::Taken { .. } | For::Loot | For::Fine))
                && x.council.guards == 0
        );
        assert!(!x.council.ruled && x.order.hard < 0.05, "hardness {}", x.order.hard);
    }
}

#[test]
fn robbers_are_people_of_the_place_who_come_from_everywhere_but_where_they_rob() {
    let mut world = found(60_000, 2, |s| s.policing.conscience = 0.005);
    let mut seen = 0;
    for _ in 0..30 * 4 {
        world.live_a_quarter();
        for (number, (x, place)) in world.settlements.list.iter().zip(&world.country.places).enumerate() {
            for id in &x.order.robbers {
                let who = place.people.iter().find(|p| p.id == *id).expect("a robber lives somewhere");
                assert!((16..50).contains(&who.years(world.country.quarter)) && who.office == 0);
                seen += 1;
            }
            for (payment, what_for) in &x.dues.list {
                let theirs = match what_for {
                    For::Taken { place, .. } => payment.coins < 0 && (*place as usize) < world.settlements.list.len(),
                    For::Loot => payment.coins > 0,
                    For::Fine => payment.coins < 0,
                    _ => continue,
                };
                assert!(theirs, "{payment:?} {what_for:?} in place {number}");
            }
        }
    }
    assert!(seen > 200, "{seen} quarters lived by robbery");
    let raided = world.settlements.list.iter().flat_map(|x| &x.chronicle);
    assert!(raided.filter(|event| matches!(event.what, What::Raided { .. })).count() > 50);
    // (That coins add up is seen to every quarter, `World::live_a_quarter`.)
    assert!(all(&world, |x| (x.order.tally.taken > 0) as u32) > 20.0);
}

/// What some villages have been like over 30 years, held to a government.
struct Held {
    hard: f32,
    /// Of 1,000 grown people.
    robbers: f32,
    thefts: f32,
    raids: f32,
    grievance: f32,
}

fn held_to(rule: Rule, change: impl Fn(&mut Settings)) -> Held {
    let mut world = found(100_000, 1, change);
    let held: Vec<usize> = (0..world.settlements.list.len())
        .step_by(3)
        .filter(|&at| world.settlements.list[at].kind == Kind::Village)
        .collect();
    held.iter().for_each(|&at| world.settlements.list[at].council.weights = rule.held());
    // (until they are as hard as they would be)
    live(&mut world, 10);
    let tally = |world: &World, of: fn(&Tally) -> u32| -> f32 {
        held.iter().map(|&at| of(&world.settlements.list[at].order.tally)).sum::<u32>() as f32
    };
    let (thefts, raids) = (tally(&world, |t| t.thefts), tally(&world, |t| t.raids));
    let (mut robbers, mut grown) = (0.0, 0.0);
    for _ in 0..30 {
        live(&mut world, 1);
        for &at in &held {
            robbers += world.settlements.list[at].order.robbers.len() as f32;
            grown += world.country.places[at].workers.iter().sum::<u32>() as f32 / 1000.0;
        }
    }
    let n = held.len() as f32;
    Held {
        hard: held.iter().map(|&at| world.settlements.list[at].order.hard).sum::<f32>() / n,
        robbers: robbers / grown,
        thefts: (tally(&world, |t| t.thefts) - thefts) / grown,
        raids: tally(&world, |t| t.raids) - raids,
        grievance: held.iter().map(|&at| world.country.places[at].usual.grievance).sum::<f32>() / n,
    }
}

#[test]
fn one_ruler_angers_people_most_but_guards_and_the_gallows_keep_them_from_crime() {
    let many = held_to(Rule::Democracy, |_| ());
    let one = held_to(Rule::Dictatorship, |_| ());
    // Nobody told them to be hard.
    assert!(one.hard > 0.5 && many.hard < 0.15, "as hard as {} under one, {} under many", one.hard, many.hard);
    assert!(one.grievance > 3.0 * many.grievance);
    assert!(one.robbers <= many.robbers + 0.05, "{} robbers under one, {} under many", one.robbers, many.robbers);
    assert!(one.thefts < many.thefts && one.raids < 0.3 * many.raids, "{} and {} raids", one.raids, many.raids);

    // It is the policing, for without it their anger turns on others.
    let mild = held_to(Rule::Dictatorship, |s| s.policing.changes = 0.0);
    assert!(mild.hard == 0.0 && mild.thefts > 3.0 * one.thefts, "{} thefts, {}", mild.thefts, one.thefts);
    let neither = held_to(Rule::Dictatorship, |s| (s.policing.changes, s.policing.guards_catch) = (0.0, 0.0));
    assert!(neither.robbers > 1.0 && neither.robbers > 5.0 * many.robbers.max(one.robbers), "{}", neither.robbers);
    assert!(neither.thefts > 10.0 * one.thefts.max(many.thefts), "{}", neither.thefts);
}

#[test]
fn a_harder_hand_everywhere_leaves_fewer_thefts_and_more_hanged() {
    let held = |hard: f32| {
        let mut world = found(60_000, 1, |s| s.policing.held = Some(hard));
        live(&mut world, 30);
        let caught: u32 = world.settlements.list.iter().map(|x| x.order.tally.thieves).sum();
        (all(&world, THEFTS), all(&world, |x| x.order.tally.hanged), caught)
    };
    let (mild, hard) = (held(0.0), held(1.0));
    assert!(hard.0 < 0.8 * mild.0, "{} thefts where hanged for, {} where not", hard.0, mild.0);
    assert!(mild.1 == 0.0 && hard.1 > 0.0 && mild.2 > 20, "{} hanged, {} let off", hard.1, mild.2);
}

#[test]
fn a_famine_brings_a_wave_of_theft_and_robbery_that_passes() {
    let mut world = found(60_000, 1, |_| ());
    world.script = Script::read("year 21: food x2\nyear 22: food x3").expect("it is written as it should be");
    let mut years = Vec::new();
    for _ in 0..28 {
        let before = all(&world, THEFTS);
        live(&mut world, 1);
        let thousand = grown(&world) / 1000.0;
        years.push((all(&world, ROBBERS) / thousand, (all(&world, THEFTS) - before) / thousand));
    }
    // (Robbers are most in its first year, until guards are hired, and thefts in
    // its second.)
    let famine = (years[20].0.max(years[21].0), years[20].1.max(years[21].1));
    let (usual, after) = (years[18], years[24]);
    assert!(famine.0 > 5.0 && famine.0 > 5.0 * usual.0, "{} robbers in the famine, {} before", famine.0, usual.0);
    assert!(famine.1 > 20.0 * usual.1.max(1.0), "{} thefts in the famine, {} before", famine.1, usual.1);
    assert!(famine.1 > famine.0, "most steal rather than rob");
    assert!(after.0 < 0.2 * famine.0 && after.1 < 0.05 * famine.1, "three years on: {} and {}", after.0, after.1);
}
