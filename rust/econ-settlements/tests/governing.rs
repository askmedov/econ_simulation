//! What must come out of who has a say: nobody sets what kind of government a
//! place has.

use econ_agents::person::{CAPTAIN, COUNCIL, GUARD, NO_OFFICE, RULER};
use econ_settlements::chronicle::What;
use econ_settlements::{Kind, Rule, Settings, Settlement, Source, World};
use std::collections::HashSet;

fn found(people: usize, seed: u64, change: impl Fn(&mut Settings)) -> World {
    let mut settings = Settings::default();
    change(&mut settings);
    World::found(people, settings, seed, 4)
}

fn live(world: &mut World, years: usize) {
    (0..years * 4).for_each(|_| _ = world.live_a_quarter());
}

/// Those large enough for a council of several.
fn villages(world: &World) -> impl Iterator<Item = (usize, &Settlement)> {
    world.settlements.list.iter().enumerate().filter(|(_, x)| x.kind >= Kind::Village && x.council.sits())
}

/// The share of villages and towns governed in one of these ways.
fn share(world: &World, rules: &[Rule]) -> f32 {
    let governed = villages(world).filter(|(_, x)| rules.contains(&x.council.rule)).count();
    governed as f32 / villages(world).count() as f32
}

const ONE: [Rule; 2] = [Rule::Lordship, Rule::Dictatorship];
const FEW: [Rule; 3] = [Rule::Aristocracy, Rule::Merchants, Rule::Scholars];
const MANY: [Rule; 1] = [Rule::Democracy];

#[test]
fn left_free_for_a_century_one_few_and_many_all_come_to_rule_and_none_everywhere() {
    let mut world = found(100_000, 1, |_| ());
    let mut seen = vec![HashSet::new(); world.settlements.list.len()];
    for year in 0..100 {
        live(&mut world, 1);
        if year >= 20 {
            villages(&world).for_each(|(at, x)| _ = seen[at].insert(x.council.rule));
        }
        if year >= 40 && year % 20 == 0 {
            let [one, few, many] = [share(&world, &ONE), share(&world, &FEW), share(&world, &MANY)];
            assert!((0.01..0.25).contains(&one), "{one} under one, in year {year}");
            assert!((0.08..0.50).contains(&few), "{few} under a few, in year {year}");
            assert!((0.40..0.90).contains(&many), "{many} under many, in year {year}");
        }
    }
    let changed = seen.iter().filter(|seen| seen.len() > 1).count() as f32 / villages(&world).count() as f32;
    assert!(changed > 0.3, "{changed} of them have changed");
    // By somebody's doing: some keep the guards, are followed by a child, or are
    // thrown out.
    let count = |is: fn(&What) -> bool| {
        let events = world.settlements.list.iter().flat_map(|x| &x.chronicle);
        events.filter(|event| is(&event.what)).count()
    };
    assert!(count(|what| matches!(what, What::SeizedPower(_))) > 20);
    assert!(count(|what| matches!(what, What::WentHome(_))) > 20);
    assert!(count(|what| matches!(what, What::Heir { .. })) > 2);
    let risings = count(|what| matches!(what, What::Rose { won: true, .. }));
    // (a village rises once in several generations)
    let a_village = villages(&world).count() as f32 * 100.0 / risings as f32;
    assert!((100.0..1000.0).contains(&a_village), "every {a_village} years");
}

#[test]
fn a_place_held_to_a_government_keeps_it_and_one_leaned_is_only_likelier_to_have_it() {
    let after = |change: &(dyn Fn(&mut Settings) + Sync)| {
        let mut world = found(40_000, 2, change);
        live(&mut world, 40);
        world
    };
    for rule in [Rule::Democracy, Rule::Aristocracy, Rule::Scholars, Rule::Dictatorship] {
        let world = after(&|s| s.governing.weights = rule.held().expect("it can be held"));
        assert!(share(&world, &[rule]) > 0.95, "{} where held to {}", share(&world, &[rule]), rule.name());
    }
    let free = after(&|_| ());
    let leaned = after(&|s| s.governing.weights[Source::Family as usize] = 3.0);
    let (by_itself, now) = (share(&free, &[Rule::Aristocracy]), share(&leaned, &[Rule::Aristocracy]));
    assert!(now > by_itself + 0.3, "{by_itself} are aristocracies by themselves, {now} when leaned to it");
    assert!(now < 1.0 || villages(&leaned).any(|(_, x)| x.council.risings > 0), "it isn't held");
}

#[test]
fn under_one_ruler_the_same_places_pay_more_and_lose_people_against_being_ruled_by_many() {
    let run = |rule: Rule| {
        let mut world = found(100_000, 1, |_| ());
        // (every third village; the others go their own way)
        let held: Vec<usize> = (0..world.settlements.list.len()).step_by(3).collect();
        let held: Vec<usize> =
            held.into_iter().filter(|&at| world.settlements.list[at].kind == Kind::Village).collect();
        held.iter().for_each(|&at| world.settlements.list[at].council.weights = rule.held());
        live(&mut world, 40);
        let sum = |of: fn(&Settlement) -> f32| held.iter().map(|&at| of(&world.settlements.list[at])).sum::<f32>();
        let grievance = held.iter().map(|&at| world.country.places[at].usual.grievance).sum::<f32>();
        let n = held.len() as f32;
        (sum(|x| x.people as f32), sum(|x| x.purse.levy) / n, sum(|x| x.council.guards as f32) / n, grievance / n)
    };
    let (many, one) = (run(Rule::Democracy), run(Rule::Dictatorship));
    assert!(one.0 < 0.96 * many.0, "{} people under one, {} under many", one.0, many.0);
    assert!(one.1 > 2.0 * many.1, "a levy of {} under one, {} under many", one.1, many.1);
    assert!(one.2 > 3.0 * many.2, "{} guards under one, {} under many", one.2, many.2);
    assert!(one.3 > 2.0 * many.3, "a grievance of {} under one, {} under many", one.3, many.3);
}

#[test]
fn councils_do_not_much_worse_than_the_fixed_rule_and_differ_more() {
    let run = |councils: bool| {
        let mut world = found(100_000, 1, |s| s.governing.councils = councils);
        live(&mut world, 60);
        let levies: Vec<f32> =
            world.settlements.list.iter().filter(|x| x.kind == Kind::Village).map(|x| x.purse.levy).collect();
        let usual = levies.iter().sum::<f32>() / levies.len() as f32;
        let spread = (levies.iter().map(|x| (x - usual).powi(2)).sum::<f32>() / levies.len() as f32).sqrt();
        (world.settlements.census().all_people() as f32, usual, spread)
    };
    let (rule, councils) = (run(false), run(true));
    assert!((0.92..1.01).contains(&(councils.0 / rule.0)), "{} people, {} under the rule", councils.0, rule.0);
    assert!((0.008..0.03).contains(&councils.1), "a levy of {}", councils.1);
    assert!(councils.2 > 2.0 * rule.2, "levies differ by {}, and {} under the rule", councils.2, rule.2);
}

#[test]
fn those_in_office_are_people_of_the_place_and_nobody_else_holds_one() {
    let mut world = found(60_000, 3, |s| s.governing.raiders = 0.1);
    for _ in 0..15 {
        live(&mut world, 1);
        for (x, place) in world.settlements.list.iter().zip(&world.country.places) {
            let (c, quarter) = (&x.council, world.country.quarter);
            let of = |office: u8| place.people.iter().filter(move |p| p.office == office);
            let seats: HashSet<u32> = c.seats.iter().map(|seat| seat.id).collect();
            assert_eq!(seats.len(), c.seats.len(), "nobody sits twice");
            assert!(c.seats.len() <= [0, 0, 1, 5, 12, 24][x.kind as usize].max(c.seats.len().min(12)));
            assert!(of(COUNCIL).all(|p| seats.contains(&p.id)));
            let sit = place.people.iter().filter(|p| seats.contains(&p.id));
            assert_eq!(sit.clone().count(), c.seats.len(), "all who sit live here");
            assert!(sit.into_iter().all(|p| p.office != NO_OFFICE && p.office != GUARD && p.years(quarter) >= 25));
            assert_eq!(of(GUARD).count(), c.guards as usize);
            let leads: Vec<u32> = of(CAPTAIN).chain(of(RULER)).map(|p| p.id).collect();
            assert!(leads.len() <= 1 && leads.iter().all(|&id| id == c.captain));
            assert_eq!(of(RULER).count(), c.ruled as usize);
            assert!(c.guards == 0 || x.kind >= Kind::Village || x.council.weights.is_some());
        }
    }
    assert!(world.settlements.list.iter().any(|x| x.council.guards > 0));
}

#[test]
fn a_council_changes_nothing_elsewhere_but_through_people_who_come_and_go() {
    let (mut free, mut held) = (found(60_000, 1, |_| ()), found(60_000, 1, |_| ()));
    let place = villages_of(&held)[3];
    held.settlements.list[place].council.weights = Rule::Dictatorship.held();
    // (the first councils meet when a year is over)
    live(&mut free, 1);
    live(&mut held, 1);
    for (at, (a, b)) in free.settlements.list.iter().zip(&held.settlements.list).enumerate() {
        assert_eq!(a == b, at != place, "place {at}");
    }
}

fn villages_of(world: &World) -> Vec<usize> {
    let list = world.settlements.list.iter().enumerate();
    list.filter(|(_, x)| x.kind == Kind::Village).map(|(at, _)| at).collect()
}

#[test]
fn whoever_is_thrown_out_does_not_sit_again_for_a_generation() {
    // (where only family counts a few sit for long, and are thrown out)
    let weights = Rule::Aristocracy.held().expect("it can be held");
    let mut world = found(40_000, 1, |s| (s.governing.weights, s.governing.anger) = (weights, 12.0));
    let sit = |world: &World, at: usize| -> HashSet<u32> {
        world.settlements.list[at].council.seats.iter().map(|seat| seat.id).collect()
    };
    let places = world.settlements.list.len();
    let mut out: Vec<(usize, usize, HashSet<u32>)> = Vec::new();
    for year in 1..=40 {
        let before: Vec<(HashSet<u32>, u16)> =
            (0..places).map(|at| (sit(&world, at), world.settlements.list[at].council.risings)).collect();
        live(&mut world, 1);
        for (at, (sat, risings)) in before.into_iter().enumerate() {
            let x = &world.settlements.list[at];
            let won = x.chronicle.iter().rev().take(4).any(|event| {
                matches!(event.what, What::Rose { won: true, .. }) && event.quarter > (year as i32 - 1) * 4
            });
            if x.council.risings > risings && won {
                out.push((year, at, sat));
            }
        }
        for (then, at, sat) in &out {
            assert!(year - then >= 20 || sit(&world, *at).is_disjoint(sat), "one of them is back in place {at}");
        }
    }
    assert!(out.len() > 10, "{} councils were thrown out", out.len());
}

#[test]
fn guards_keep_most_of_the_danger_away_when_raiders_come() {
    // Everywhere all the time, so that it can be seen in a few years.
    let deaths = |helps: f32| {
        let mut world = found(60_000, 1, |s| {
            (s.governing.raiders, s.governing.guards_help, s.governing.raiders_kill) = (1.0, helps, 0.01);
        });
        (0..20).map(|_| world.live_a_quarter().deaths).sum::<u64>() as f32
    };
    let (guarded, not) = (deaths(0.8), deaths(0.0));
    assert!(guarded < 0.85 * not, "{guarded} deaths with guards who help, {not} with some who don't");
}
