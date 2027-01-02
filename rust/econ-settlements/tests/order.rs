//! What must come out of how places keep order: how many guards they hire, and
//! how hard they punish. Who robs is for the people to decide, and that is seen
//! to by `econ-agents`.

use econ_agents::Script;
use econ_settlements::order::Tally;
use econ_settlements::payments::For;
use econ_settlements::{Kind, Rule, Settings, Settlement, World};
use std::collections::HashMap;

fn found(people: usize, seed: u64, change: impl Fn(&mut Settings)) -> World {
    let mut settings = Settings::default();
    change(&mut settings);
    World::found(people, settings, seed, 2)
}

fn live(world: &mut World, years: usize) {
    (0..years * 4).for_each(|_| _ = world.live_a_quarter());
}

fn grown(world: &World) -> f32 {
    world.country.places.iter().flat_map(|place| place.workers).sum::<u32>() as f32
}

fn all(world: &World, of: impl Fn(&Settlement) -> u32) -> f32 {
    world.settlements.list.iter().map(of).sum::<u32>() as f32
}

/// Lives some years. Gives back the robberies a year of 1,000 grown people, and
/// how many were hanged.
fn crime(world: &mut World, years: usize) -> (f32, f32) {
    let now = |world: &World| [all(world, |x| x.order.tally.robberies), all(world, |x| x.order.tally.hanged)];
    let before = now(world);
    live(world, years);
    let now = now(world);
    ((now[0] - before[0]) * 1000.0 / grown(world) / years as f32, now[1] - before[1])
}

const FAMINE: &str = "year 11: food x2\nyear 12: food x3";

fn in_a_famine(seed: u64, change: impl Fn(&mut Settings)) -> World {
    let mut world = found(50_000, seed, change);
    world.script = Script::read(FAMINE).expect("it is written as it should be");
    live(&mut world, 10);
    world
}

#[test]
fn where_nobody_turns_to_crime_nobody_hires_guards_and_nobody_rules_alone() {
    let mut world = in_a_famine(1, |s| s.policing.crime = false);
    live(&mut world, 10);
    for x in &world.settlements.list {
        let of_crime = |due: &(_, For)| matches!(due.1, For::Taken { .. } | For::Loot | For::Fine);
        assert!(x.order.tally == Tally::default() && !x.dues.list.iter().any(of_crime));
        assert!(x.council.guards == 0 && !x.council.ruled && x.order.hard < 0.05, "hardness {}", x.order.hard);
    }
}

#[test]
fn whoever_robs_is_told_by_the_agents_and_every_robbery_is_seen_to() {
    let mut world = in_a_famine(2, |s| s.policing.hard = Some(0.6));
    let mut taken: HashMap<u32, i64> = HashMap::new();
    let (mut seen, mut hanged, mut fled) = (0, 0, 0);
    for _ in 0..3 * 4 {
        let before: Vec<Tally> = world.settlements.list.iter().map(|x| x.order.tally).collect();
        let list = world.settlements.list.iter().enumerate();
        let to_hang: Vec<(usize, u32)> =
            list.flat_map(|(at, x)| x.order.to_hang.iter().map(move |&id| (at, id))).collect();
        world.live_a_quarter();
        for (at, id) in to_hang {
            let lives = world.country.places.iter().position(|place| place.people.iter().any(|p| p.id == id));
            assert!(lives != Some(at), "who was to hang is dead");
            (hanged, fled) = (hanged + lives.is_none() as u32, fled + lives.is_some() as u32);
        }
        for ((x, answer), before) in world.settlements.list.iter().zip(&world.country.answers).zip(before) {
            let (mut told, now) = (answer.robbers.clone(), x.order.tally);
            told.sort_unstable();
            assert_eq!(x.order.robbers, told);
            assert_eq!((now.robberies - before.robberies) as usize, told.len());
            assert_eq!((now.hanged - before.hanged) as usize, x.order.to_hang.len());
            assert!(x.order.to_hang.iter().all(|id| told.contains(id)) && now.caught >= now.hanged);
            for (payment, what_for) in &x.dues.list {
                match what_for {
                    For::Taken { by } => {
                        assert!(payment.coins < 0 && told.contains(by) && payment.person != *by);
                        *taken.entry(*by).or_default() -= payment.coins;
                    }
                    // (the quarter after, and never more than they took)
                    For::Loot => {
                        let left = taken.get_mut(&payment.person).expect("they took something");
                        *left -= payment.coins;
                        assert!(payment.coins > 0 && *left >= 0);
                    }
                    For::Fine => assert!(payment.coins < 0 && told.contains(&payment.person)),
                    _ => continue,
                }
                seen += 1;
            }
        }
    }
    assert!(seen > 500, "{seen} payments");
    // (A few were about to move away, and got away.)
    assert!(hanged > 20 && fled * 10 < hanged, "{hanged} hanged, {fled} fled");
    // (That coins add up is seen to every quarter, `World::live_a_quarter`.)
}

#[test]
fn a_famine_brings_a_wave_of_robberies_and_guards_and_both_pass() {
    let mut world = in_a_famine(1, |_| ());
    let guards = |world: &World| all(world, |x| x.council.guards) * 1000.0 / grown(world);
    let quiet = all(&world, |x| x.order.tally.robberies) * 100.0 / grown(&world);
    assert!(quiet < 1.0 && guards(&world) < 1.0, "{quiet} robberies, {} guards", guards(&world));
    let famine = crime(&mut world, 2).0;
    assert!((30.0..250.0).contains(&famine), "{famine} robberies in the famine");
    assert!(guards(&world) > 5.0, "{} guards", guards(&world));
    live(&mut world, 1);
    assert!(crime(&mut world, 2).0 < 0.05 * famine);
    live(&mut world, 10);
    assert!(guards(&world) < 5.0, "{} guards ten years later", guards(&world));
}

#[test]
fn guards_and_a_hard_hand_each_keep_people_from_robbing_and_guards_cost_a_levy() {
    let lived = |guards: f32, hard: f32| {
        let held = move |s: &mut Settings| (s.policing.guards, s.policing.hard) = (Some(guards), Some(hard));
        let mut world = in_a_famine(1, held);
        let levy = world.settlements.census().levied;
        let (robberies, hanged) = crime(&mut world, 2);
        (robberies, hanged, levy)
    };
    let [neither, guarded, hard, both] = [(0.0, 0.0), (0.02, 0.0), (0.0, 1.0), (0.02, 1.0)].map(|(g, h)| lived(g, h));
    assert!(guarded.0 < 0.5 * neither.0 && hard.0 < 0.5 * neither.0, "{neither:?} {guarded:?} {hard:?}");
    assert!(both.0 < 0.5 * guarded.0.min(hard.0), "{both:?}");
    assert!(neither.1 == 0.0 && guarded.1 == 0.0 && hard.1 > 0.0);
    assert!(guarded.2 > neither.2 + 0.005, "a levy of {} and of {}", guarded.2, neither.2);
}

/// What the villages of a country have been like over 30 years, all held to one
/// government.
struct Held {
    hard: f32,
    grievance: f32,
    /// A year, of 1,000 grown people.
    robberies: f32,
}

fn held_to(rule: Rule, change: impl Fn(&mut Settings)) -> Held {
    let weights = rule.held().expect("it can be held");
    let mut world = found(50_000, 1, |s| {
        s.governing.weights = weights;
        change(s);
    });
    // (until they are as hard as they would be)
    live(&mut world, 10);
    let (robberies, _) = crime(&mut world, 30);
    let villages = || world.settlements.list.iter().zip(&world.country.places).filter(|x| x.0.kind == Kind::Village);
    let n = villages().count() as f32;
    Held {
        hard: villages().map(|x| x.0.order.hard).sum::<f32>() / n,
        grievance: villages().map(|x| x.1.usual.grievance).sum::<f32>() / n,
        robberies,
    }
}

#[test]
fn one_ruler_angers_people_most_but_guards_and_the_gallows_keep_them_from_crime() {
    let many = held_to(Rule::Democracy, |_| ());
    let one = held_to(Rule::Dictatorship, |_| ());
    // Nobody told them to be hard.
    assert!(one.hard > 0.5 && many.hard < 0.15, "as hard as {} under one, {} under many", one.hard, many.hard);
    assert!(one.grievance > 3.0 * many.grievance);
    assert!(one.robberies < many.robberies, "{} under one, {} under many", one.robberies, many.robberies);
    // It is the policing, for without it their anger turns on others.
    let neither = held_to(Rule::Dictatorship, |s| (s.policing.hard, s.policing.guards_catch) = (Some(0.0), 0.0));
    assert!(neither.robberies > 2.0 * many.robberies, "{} and {}", neither.robberies, many.robberies);
    assert!(neither.robberies > 10.0 * one.robberies, "{} and {}", neither.robberies, one.robberies);
}
