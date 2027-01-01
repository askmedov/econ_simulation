//! What buildings and their owners need: coins to single homes, food for those
//! who can't buy it, better rest, comfort in grief, and trades of their own.

use econ_agents::founding::Founding;
use econ_agents::person::{Person, BUILDING, FARMING, GUARD, GUARDING, INNKEEPING, TRADES};
use econ_agents::{Conditions, Country, Payment, Settings, StandIn, Totals};
use std::collections::HashMap;

fn found(people: usize) -> Country {
    Country::found(people, &Founding::default(), Settings::default(), &Conditions::default(), 1, 4)
}

/// Plenty of homes in every place.
fn roomy() -> StandIn {
    StandIn { room: 3.0, takes_in: 1.0, ..StandIn::default() }
}

fn live_with(country: &mut Country, change: impl Fn(usize, &mut Conditions)) -> Totals {
    let mut conditions = roomy().for_all(country);
    conditions.iter_mut().enumerate().for_each(|(number, c)| change(number, c));
    country.live_a_quarter(&conditions)
}

fn live(country: &mut Country, quarters: usize, change: impl Fn(usize, &mut Conditions)) -> Totals {
    (0..quarters).map(|_| live_with(country, &change)).last().expect("some quarters")
}

fn everybody(country: &Country) -> impl Iterator<Item = &Person> {
    country.places.iter().flat_map(|p| &p.people)
}

fn average(of: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = of.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / n
}

fn once(person: u32, coins: i64) -> Payment {
    Payment { person, coins, lasting: false }
}

#[test]
fn every_coin_paid_to_a_home_or_taken_from_it_is_accounted_for() {
    let mut country = found(20_000);
    live(&mut country, 4, |_, _| ());
    for quarter in 0..12 {
        // One in twenty is paid, as many are charged, some of them far more than
        // they hold, and some who never lived are asked too.
        let mut conditions = roomy().for_all(&country);
        let (mut to_give, mut to_take) = (0, 0);
        for (place, c) in country.places.iter().zip(&mut conditions) {
            for p in place.people.iter().filter(|p| p.id % 10 == quarter % 10) {
                let coins = if p.id % 20 < 10 { 50 } else { -((p.id % 3000) as i64) };
                *if coins > 0 { &mut to_give } else { &mut to_take } += coins.abs();
                c.payments.push(once(p.id, coins));
            }
            c.payments.push(once(u32::MAX - 7, 1000));
            to_give += 1000;
        }
        // (that the coins held are right is checked each quarter, by the country)
        let totals = country.live_a_quarter(&conditions);
        let (mut not_given, mut not_taken) = (0, 0);
        for (answer, c) in country.answers.iter().zip(&conditions) {
            assert!(answer.unpaid.contains(&once(u32::MAX - 7, 1000)));
            for left in &answer.unpaid {
                let asked = c.payments.iter().find(|payment| payment.person == left.person).unwrap();
                assert!(left.coins.signum() == asked.coins.signum() && left.coins.abs() <= asked.coins.abs());
                *if left.coins > 0 { &mut not_given } else { &mut not_taken } += left.coins.abs();
            }
        }
        assert_eq!((totals.given + not_given, totals.taken + not_taken), (to_give, to_take));
        assert!(totals.given > 0 && totals.taken > 0 && not_taken > 0);
        assert!(country.places.iter().flat_map(|p| &p.homes).all(|home| home.coins >= 0));
    }
}

#[test]
fn a_home_gives_up_no_more_than_it_holds_and_what_comes_first_is_done_first() {
    let mut country = found(5_000);
    live(&mut country, 8, |_, _| ());
    let place = &country.places[3];
    let p = place.people.iter().find(|p| p.years(country.quarter) > 30).unwrap();
    let (id, held) = (p.id, place.homes[p.home as usize].coins);
    let try_out = |payments: Vec<Payment>| {
        let mut country = country.clone();
        live_with(&mut country, |number, c| {
            if number == 3 {
                c.payments = payments.clone();
            }
        });
        country.answers[3].clone()
    };
    // All it holds and has just earned, and not a farthing more.
    let all = try_out(vec![once(id, -1_000_000)]);
    assert!(all.taken >= held && all.taken < held + 3000, "{} taken of {held}", all.taken);
    assert_eq!(all.unpaid, [once(id, all.taken - 1_000_000)]);
    let first_given = try_out(vec![once(id, 500), once(id, -1_000_000)]);
    assert_eq!((first_given.given, first_given.taken), (500, all.taken + 500));
    let first_taken = try_out(vec![once(id, -1_000_000), once(id, 500)]);
    assert_eq!((first_taken.given, first_taken.taken), (500, all.taken));
}

#[test]
fn guards_who_are_paid_live_as_well_as_others_and_count_on_their_wages() {
    let mut country = found(50_000);
    live(&mut country, 8, |_, _| ());
    let quarter = country.quarter;
    let people = country.places.iter_mut().flat_map(|p| &mut p.people);
    let chosen = people.filter(|p| p.id % 10 == 0 && (20..45).contains(&p.years(quarter)));
    let guards: Vec<u32> = chosen.map(|p| (p.office = GUARD, p.id).1).collect();
    let after = |wages: i64, lasting: bool| {
        let mut country = country.clone();
        for _ in 0..20 {
            let mut conditions = roomy().for_all(&country);
            for (place, c) in country.places.iter().zip(&mut conditions) {
                let guards = place.people.iter().filter(|p| p.office == GUARD);
                c.payments = guards.map(|p| Payment { person: p.id, coins: wages, lasting }).collect();
            }
            country.live_a_quarter(&conditions);
        }
        let alive = everybody(&country).filter(|p| guards.binary_search(&p.id).is_ok());
        let at_home = |p: &Person| country.places.iter().find(|x| x.people.iter().any(|q| q.id == p.id)).unwrap();
        let some: Vec<&Person> = alive.collect();
        let held = some.iter().step_by(8).map(|p| {
            let home = &at_home(p).homes[p.home as usize];
            home.coins as f64 / home.members as f64
        });
        (average(held), average(some.iter().map(|p| p.satisfaction as f64 / 65535.0)))
    };
    let (unpaid, paid, by_surprise) = (after(0, true), after(95, true), after(95, false));
    println!("coins a head and satisfaction: unpaid {unpaid:.3?}, paid {paid:.3?}, paid as a gift each time {by_surprise:.3?}");
    assert!(paid.0 > 1.15 * unpaid.0 && paid.1 > unpaid.1 + 0.005);
    assert!(paid != by_surprise, "what they can count on, they reckon with");
}

#[test]
fn rent_and_wages_weigh_in_what_life_offers_even_for_those_who_live_alone() {
    let mut country = found(30_000);
    live(&mut country, 8, |_, _| ());
    let offered = |coins: i64, lasting: bool| {
        let mut country = country.clone();
        live_with(&mut country, |_, _| ());
        // (one quarter, paid to all or by all who live alone)
        let mut conditions = roomy().for_all(&country);
        for (place, c) in country.places.iter().zip(&mut conditions) {
            let alone = place.people.iter().filter(|p| {
                let home = &place.homes[p.home as usize];
                home.members == 1 && !home.lodges && home.coins > 200
            });
            c.payments = alone.map(|p| Payment { person: p.id, coins, lasting }).collect();
        }
        let whom: Vec<Vec<u32>> = conditions.iter().map(|c| c.payments.iter().map(|p| p.person).collect()).collect();
        country.live_a_quarter(&conditions);
        let mut all = HashMap::new();
        for (number, place) in country.places.iter().enumerate() {
            let offer = country.prospects(number).under(&conditions[number], 0..place.people.len());
            let named = place.people.iter().zip(offer).filter(|(p, _)| {
                let home = &place.homes[p.home as usize];
                whom[number].contains(&p.id) && home.members == 1 && !home.lodges
            });
            all.extend(named.map(|(p, offer)| (p.id, offer as f64)));
        }
        all
    };
    let all = [offered(-100, true), offered(-100, false), offered(0, true), offered(100, false), offered(100, true)];
    let common: Vec<u32> = all[0].keys().copied().filter(|id| all.iter().all(|of| of.contains_key(id))).collect();
    let [rent, fine, nothing, gift, wages] = all.each_ref().map(|of| average(common.iter().map(|id| of[id])));
    println!(
        "{} alone: rent {rent:.4}, a fine {fine:.4}, nothing {nothing:.4}, a gift {gift:.4}, wages {wages:.4}",
        common.len()
    );
    // What lasts weighs more than the same coins for once.
    assert!(common.len() > 50 && rent < fine - 0.01 && fine < nothing && nothing < gift && gift < wages - 0.002);
}

#[test]
fn relief_feeds_only_those_who_lack_food_the_hungriest_first() {
    let mut country = found(30_000);
    live(&mut country, 8, |_, _| ());
    // Food is so dear that what they hold is soon spent.
    let dear = |c: &mut Conditions| c.food_price *= 12;
    live(&mut country, 2, |_, c| dear(c));
    let lived = |relief: u32| {
        let mut country = country.clone();
        let totals = live_with(&mut country, |_, c| {
            dear(c);
            c.relief = relief;
        });
        (country, totals)
    };
    // (how well each was fed shows in what they were provided with)
    let fed = |country: &Country| -> HashMap<u32, u8> { everybody(country).map(|p| (p.id, p.provided)).collect() };
    let (without, hungry) = lived(0);
    let (some, a_little) = lived(20);
    let (enough, plenty) = lived(1_000_000);
    println!("hungry: {}, {} with food for 20 a place, {} with plenty", hungry.hungry, a_little.hungry, plenty.hungry);
    assert!(hungry.hungry > 3000 && plenty.hungry == 0);
    assert_eq!(hungry.relief_used, 0);
    let was = fed(&without);
    for (place, answer) in some.places.iter().zip(&some.answers) {
        assert!(answer.relief_used <= 20_000);
        // All of it is used, but for crumbs, where enough people lack food.
        let lacks = |p: &&Person| was.get(&p.id).is_some_and(|&x| x < 180);
        if place.people.iter().filter(lacks).count() > 100 {
            assert!(answer.relief_used > 19_000, "{}", answer.relief_used);
        }
        // Nobody who got any is better off for it than somebody who got none.
        let (mut best_helped, mut worst_left) = (0, 255);
        // (the newborn haven't eaten yet)
        for p in place.people.iter().filter(|p| (p.born as i32) < country.quarter - 1) {
            match was.get(&p.id) {
                Some(&before) if p.provided > before.saturating_add(1) => best_helped = best_helped.max(p.provided),
                Some(&before) if p.provided == before => worst_left = worst_left.min(p.provided),
                _ => (),
            }
        }
        // (the warmth of a home counts a little too)
        assert!(best_helped as f32 <= worst_left as f32 * 1.34 + 2.0, "{best_helped} {worst_left}");
    }
    let now = fed(&enough);
    assert!(was.iter().all(|(id, before)| now.get(id).is_none_or(|now| now >= before)));
    // Those who have enough get nothing, whatever there is.
    let mut easy = country.clone();
    assert_eq!(live_with(&mut easy, |_, c| (c.food_price, c.relief) = (1, 1000)).relief_used, 0);
}

#[test]
fn an_almshouse_saves_lives_in_a_famine() {
    let mut country = found(50_000);
    live(&mut country, 12, |_, _| ());
    let died = |share: f32| {
        let mut country = country.clone();
        let (mut died, mut used) = (0, 0);
        for _ in 0..12 {
            let people: Vec<usize> = country.places.iter().map(|p| p.people.len()).collect();
            let totals = live_with(&mut country, |number, c| {
                c.food_price *= 3;
                c.relief = (people[number] as f32 * share) as u32;
            });
            died += totals.deaths;
            used += totals.relief_used / 1000;
        }
        (died, used)
    };
    let [none, some, much] = [0.0, 0.03, 0.3].map(died);
    println!("died in three years, and portions used: {none:?} without relief, {some:?} with some, {much:?} with much");
    assert!(some.0 < none.0 && much.0 < some.0 && much.0 * 20 < none.0 * 19);
}

#[test]
fn better_rest_pleases_for_a_few_years_and_is_missed_when_it_ends() {
    let mut with = found(50_000);
    live(&mut with, 20, |_, _| ());
    let mut without = with.clone();
    let mut gain = Vec::new();
    for quarter in 0..36 {
        let gives = if quarter < 24 { 1.5 } else { 1.0 };
        let now = live_with(&mut with, |_, c| c.rest_gives = gives).average_satisfaction();
        gain.push(now - live_with(&mut without, |_, _| ()).average_satisfaction());
    }
    println!(
        "{:+.4} at once, {:+.4} after 2 years, {:+.4} after 6; gone: {:+.4}",
        gain[0], gain[8], gain[23], gain[24]
    );
    assert!(gain[0] > 0.008 && gain[23] < 0.3 * gain[0] && gain[24] < -0.5 * gain[0]);
}

#[test]
fn people_come_to_where_a_day_of_rest_gives_more() {
    let moved = |gives: f32| {
        let mut country = found(50_000);
        live(&mut country, 20, |_, _| ());
        let (mut came, mut went) = (0, 0);
        for _ in 0..40 {
            live_with(&mut country, |number, c| c.rest_gives = if number % 4 == 0 { gives } else { 1.0 });
            came += country.answers.iter().step_by(4).map(|a| a.came).sum::<u32>();
            went += country.answers.iter().step_by(4).map(|a| a.went).sum::<u32>();
        }
        (came, went)
    };
    let (usual, better) = (moved(1.0), moved(1.5));
    println!("came and went in ten years: {usual:?} as usual, {better:?} where rest gives half as much again");
    assert!(better.0 * 2 > usual.0 * 3 && better.1 < usual.1);
}

#[test]
fn with_comfort_grief_passes_sooner() {
    let mut country = found(50_000);
    live(&mut country, 12, |_, _| ());
    for p in country.places.iter_mut().flat_map(|p| &mut p.people) {
        p.grief = 255;
    }
    let left = |comfort: f32, quarters: usize| {
        let mut country = country.clone();
        // (nobody dies who would be mourned: only the old grief counts)
        live(&mut country, quarters, |_, c| c.comfort = comfort);
        average(everybody(&country).filter(|p| p.born < 0).map(|p| p.grief as f64 / 255.0))
    };
    let (usual, soon) = (left(1.0, 4), left(2.0, 4));
    println!("of a great grief {usual:.2} is left after a year, and {soon:.2} with comfort");
    assert!(soon < 0.6 * usual && left(0.0, 4) > 0.95);
}

#[test]
fn a_new_trade_is_taken_up_where_there_is_work_and_pay_for_it_and_left_when_there_is_none() {
    let trades = [BUILDING, INNKEEPING, GUARDING];
    let mut country = found(50_000);
    live(&mut country, 8, |_, _| ());
    assert!(everybody(&country).all(|p| (p.trade as usize) < BUILDING), "nobody takes up what isn't there");
    let wanted = |country: &Country| -> Vec<[u32; TRADES]> {
        let for_each = |p: &econ_agents::Place| {
            let grown = p.workers.iter().sum::<u32>();
            std::array::from_fn(|t| (grown / 50).saturating_sub(p.workers[t] + p.apprentices[t]))
        };
        country.places.iter().map(for_each).collect()
    };
    let share = |country: &Country, t: usize| {
        let all: u32 = country.places.iter().flat_map(|p| p.workers).sum();
        country.places.iter().map(|p| p.workers[t]).sum::<u32>() as f64 / all as f64
    };
    for _ in 0..40 {
        let wanted = wanted(&country);
        live_with(&mut country, |number, c| {
            // (only in every second place)
            for t in trades.into_iter().filter(|_| number % 2 == 0) {
                (c.pay[t], c.openings[t]) = (320.0, wanted[number][t]);
            }
        });
    }
    let shares = trades.map(|t| share(&country, t));
    println!("after ten years building, innkeeping and guarding take up {shares:.4?}");
    assert!(shares.iter().all(|share| (0.007..0.011).contains(share)));
    for (number, place) in country.places.iter().enumerate() {
        assert!(number % 2 == 0 || trades.iter().all(|&t| place.workers[t] == 0), "none where there is no work");
    }
    let guards = everybody(&country).filter(|p| p.trade as usize == GUARDING && p.earned > 0);
    let earned = average(guards.map(|p| p.earned as f64));
    let farmers =
        average(everybody(&country).filter(|p| p.trade as usize == FARMING && p.earned > 0).map(|p| p.earned as f64));
    assert!(earned > 1.3 * farmers, "{earned} against {farmers}");
    // The work is gone: they go back to the land.
    live(&mut country, 12, |_, _| ());
    let left = trades.map(|t| share(&country, t));
    println!("three years after there is none: {left:.4?}");
    assert!(left.iter().all(|&left| left < 0.001));
}

#[test]
fn a_provided_for_country_comes_out_the_same_on_any_number_of_cores_and_by_ones_or_eights() {
    let run = |cores: usize, eight: bool| {
        let mut country = found(20_000);
        (country.cores, country.eight) = (cores, eight);
        for _ in 0..24 {
            let mut conditions = roomy().for_all(&country);
            for (number, (place, c)) in country.places.iter().zip(&mut conditions).enumerate() {
                let n = number as u32;
                let some = place.people.iter().filter(|p| p.id % 9 == 0);
                let pay =
                    some.map(|p| Payment { person: p.id, coins: p.id as i64 % 200 - 120, lasting: p.id % 2 == 0 });
                c.payments = pay.collect();
                (c.relief, c.food_price) = (n % 30, c.food_price * 4);
                (c.rest_gives, c.comfort) = (1.0 + (n % 5) as f32 * 0.2, 1.0 + (n % 3) as f32);
                (c.pay[GUARDING], c.openings[GUARDING]) = (250.0, 1);
            }
            country.live_a_quarter(&conditions);
        }
        country
    };
    let (one, eight) = (run(1, false), run(4, true));
    assert!(one.places.iter().zip(&eight.places).all(|(a, b)| a.people == b.people && a.homes == b.homes));
    assert!(one.answers == eight.answers);
}

#[test]
fn a_council_can_ask_what_better_rest_is_worth() {
    let mut country = found(20_000);
    live(&mut country, 12, |_, _| ());
    let usual = roomy().for_all(&country);
    let mut gains = Vec::new();
    for (number, place) in country.places.iter().enumerate() {
        let better = Conditions { rest_gives: 1.3, ..usual[number].clone() };
        let [was, now] = [&usual[number], &better].map(|c| country.prospects(number).under(c, 0..place.people.len()));
        gains.extend(was.iter().zip(&now).map(|(was, now)| (now - was) as f64));
    }
    let gain = average(gains.iter().copied());
    println!("a day's rest that gives a third more is worth {gain:+.4}");
    assert!(gain > 0.002 && gains.iter().all(|&gain| gain >= 0.0));
}
