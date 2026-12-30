//! How people decide: what must come out of each choosing for themselves.

use econ_agents::founding::Founding;
use econ_agents::person::{Person, FINE, TEACHING, TRADES};
use econ_agents::{Conditions, Country, Settings, StandIn, Totals};
use std::collections::HashMap;

const FARMING: usize = 0;
const CRAFTS: usize = 2;

fn found(people: usize) -> Country {
    Country::found(people, &Founding::default(), Settings::default(), &Conditions::default(), 1, 4)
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

fn by_id(country: &Country) -> HashMap<u32, Person> {
    everybody(country).map(|p| (p.id, *p)).collect()
}

fn average(of: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = of.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / f64::max(n, 1.0)
}

/// The stand-in with every place alike and no homes to be had: here people
/// only change what they do, not where they live.
fn still() -> StandIn {
    StandIn::alike()
}

/// Craftsmen at the start, and in which quarter each left the craft, once
/// something has changed.
fn when_craftsmen_left(country: &mut Country, around: &StandIn, quarters: usize) -> Vec<(Person, Option<usize>)> {
    let grown = |p: &&Person| p.years(country.quarter) >= 14;
    let mut craftsmen: HashMap<u32, (Person, Option<usize>)> =
        everybody(country).filter(grown).filter(|p| p.trade as usize == CRAFTS).map(|p| (p.id, (*p, None))).collect();
    for quarter in 0..quarters {
        live(country, around, 1);
        for p in everybody(country) {
            if let Some((_, left)) = craftsmen.get_mut(&p.id) {
                if p.trade as usize != CRAFTS && left.is_none() {
                    *left = Some(quarter);
                }
            }
        }
    }
    craftsmen.into_values().collect()
}

#[test]
fn when_pay_in_crafts_is_halved_craftsmen_leave_over_some_quarters_the_decisive_first() {
    let mut country = found(100_000);
    live(&mut country, &still(), 12);
    let mut around = still();
    around.usual.pay[CRAFTS] /= 2.0;
    let craftsmen = when_craftsmen_left(&mut country, &around, 24);
    let mut left = [0; 24];
    craftsmen.iter().filter_map(|c| c.1).for_each(|quarter| left[quarter] += 1);
    println!("{} craftsmen, leaving by quarter {left:?}", craftsmen.len());
    let all: usize = left.iter().sum();
    assert!(all * 10 > craftsmen.len() * 3, "many leave");
    assert!(*left.iter().max().unwrap() * 2 < all, "but not all at once");
    let decisive = |from: usize, to: usize| {
        let left = craftsmen.iter().filter(|c| c.1.is_some_and(|q| (from..to).contains(&q)));
        average(left.map(|c| c.0.decisiveness as f64 / 255.0))
    };
    let (early, late) = (decisive(0, 4), decisive(8, 24));
    let stayed = average(craftsmen.iter().filter(|c| c.1.is_none()).map(|c| c.0.decisiveness as f64 / 255.0));
    println!("decisiveness of those who left early {early:.2}, late {late:.2}, not at all {stayed:.2}");
    assert!(early > late + 0.1 && late > stayed);
}

#[test]
fn in_ordinary_times_few_change_trade() {
    let mut country = found(100_000);
    live(&mut country, &still(), 20);
    let quarters = live(&mut country, &still(), 20);
    let share = average(quarters.iter().map(|t| t.changed_trade as f64 / t.grown as f64));
    println!("{:.3}% a quarter", share * 100.0);
    assert!(share < 0.01);
    // and nobody can where there are no openings
    let around = StandIn { jobs: [0.0; TRADES], ..still() };
    assert_eq!(live(&mut country, &around, 4).iter().map(|t| t.changed_trade).sum::<u64>(), 0);
}

#[test]
fn a_trade_takes_no_more_than_it_has_room_for_and_the_rest_may_ask_again() {
    let mut country = found(50_000);
    let mut around = still();
    around.usual.pay[CRAFTS] *= 2.0;
    let mut turned_away = 0;
    for _ in 0..12 {
        let before = by_id(&country);
        let conditions = around.for_all(&country);
        country.live_a_quarter(&conditions);
        for ((place, c), a) in country.places.iter().zip(&conditions).zip(&country.answers) {
            let mut got_in = [0; TRADES];
            for p in &place.people {
                let Some(was) = before.get(&p.id) else { continue };
                // (children are apprenticed, or come of age: see `learning.rs`)
                let grown = was.years(country.quarter - 1) >= 14;
                if p.trade != was.trade && grown {
                    got_in[p.trade as usize] += 1;
                    assert_eq!((p.since as i32, p.mind, p.urge), (country.quarter, 0, 0));
                    assert!(p.reads || p.trade as usize != TEACHING);
                    // (not so soon after the last change)
                    assert!(country.quarter - was.since as i32 > 2);
                }
            }
            assert_eq!(a.got_in, got_in);
            for t in 0..TRADES {
                let let_in = a.got_in[t] + a.apprenticed[t];
                assert!(let_in <= c.openings[t].min(a.wanted_in[t]));
                assert!(let_in + a.parents_refused >= c.openings[t].min(a.wanted_in[t]));
                turned_away += a.wanted_in[t] - let_in;
            }
        }
    }
    assert!(turned_away > 1000, "{turned_away}");
}

#[test]
fn a_small_gain_moves_the_decisive_and_a_great_one_most() {
    // Open doors, and more or less better pay in crafts.
    let after = |raise: f32| {
        let mut country = found(50_000);
        let mut around = StandIn { jobs: [1.0; TRADES], ..still() };
        around.usual.pay = [190.0; TRADES];
        around.usual.pay[CRAFTS] *= raise;
        let farmers: HashMap<u32, Person> = by_id(&country)
            .into_iter()
            .filter(|(_, p)| p.trade as usize == FARMING && (20..50).contains(&p.years(0)))
            .collect();
        live(&mut country, &around, 8);
        let (went, stayed): (Vec<&Person>, Vec<&Person>) =
            everybody(&country).filter(|p| farmers.contains_key(&p.id)).partition(|p| p.trade as usize == CRAFTS);
        let decisive = |of: &[&Person]| average(of.iter().map(|p| p.decisiveness as f64 / 255.0));
        let share = went.len() as f64 / (went.len() + stayed.len()) as f64;
        println!(
            "pay x {raise}: {share:.3} went, decisiveness {:.2} against {:.2}",
            decisive(&went),
            decisive(&stayed)
        );
        (share, decisive(&went) - decisive(&stayed))
    };
    let (none, _) = after(1.0);
    let (some, apart) = after(1.4);
    let (most, _) = after(4.0);
    assert!(none < 0.02 && some > 0.02 && some < 0.6 && most > 0.8, "{none} {some} {most}");
    assert!(apart > 0.15);
}

#[test]
fn a_healer_sees_the_ill_and_the_most_ill_first_and_those_who_cannot_pay_go_without() {
    // (With healers and without them the last quarter is the same up to when
    // they see people, so what differs is what they did.)
    let run = |patients_a_healer: f32, fee: u32| {
        let mut country = found(50_000);
        live(&mut country, &still(), 8);
        let mut around = StandIn { patients_a_healer, ..still() };
        around.usual.healer_fee = fee;
        let total = live(&mut country, &around, 1).remove(0);
        (by_id(&country), total, country.answers.iter().map(|a| a.fees).sum::<i64>())
    };
    let (without, _, none) = run(0.0, 20);
    assert_eq!(none, 0);
    let went = |with: &HashMap<u32, Person>, went: bool| {
        let of = without.values().filter(|p| (with[&p.id].health > p.health) == went).map(|p| p.health as f64);
        average(of) / FINE as f64
    };
    let (enough, total, fees) = run(15.0, 20);
    println!(
        "seen {} of {} ill, of health {:.2}; the others {:.2}",
        total.saw_healer,
        total.ill,
        went(&enough, true),
        went(&enough, false)
    );
    assert_eq!(fees, total.saw_healer as i64 * 20);
    assert!(went(&enough, true) < went(&enough, false) - 0.2);
    let (short, fewer, _) = run(2.0, 20);
    println!("with little room {} seen, of health {:.2}", fewer.saw_healer, went(&short, true));
    assert!(fewer.saw_healer < total.saw_healer / 2 && went(&short, true) < went(&enough, true) - 0.05);
    // (enough for a quarter's food for 25 people)
    let (_, dear, _) = run(15.0, 1500);
    println!("at 75 times the fee {} seen", dear.saw_healer);
    assert!(dear.saw_healer > 0 && dear.saw_healer < total.saw_healer / 2);
    let (_, out_of_reach, _) = run(15.0, 1_000_000_000);
    assert_eq!(out_of_reach.saw_healer, 0);
}

#[test]
fn healers_save_lives() {
    let deaths = |patients_a_healer: f32| {
        let mut country = found(200_000);
        let quarters = live(&mut country, &StandIn { patients_a_healer, ..still() }, 12);
        quarters[4..].iter().map(|t| t.deaths).sum::<u64>() as f64
    };
    let (with, without) = (deaths(15.0), deaths(0.0));
    println!("{with} die with healers, {without} without");
    assert!(with < without * 0.97);
}

#[test]
fn the_thrifty_keep_more_and_people_settle_on_what_to_keep() {
    let mut country = found(100_000);
    let kept = |country: &Country, thrifty: bool| {
        let grown = everybody(country).filter(|p| p.years(country.quarter) >= 20 && (p.thrift > 170) == thrifty);
        average(grown.filter(|p| thrifty || p.thrift < 85).map(|p| p.keeps as f64 / 10.0))
    };
    live(&mut country, &still(), 40);
    let (thrifty, free) = (kept(&country, true), kept(&country, false));
    live(&mut country, &still(), 20);
    let (later, free_later) = (kept(&country, true), kept(&country, false));
    println!("the thrifty would keep {thrifty:.1}, five years on {later:.1}; the others {free:.1}, {free_later:.1}");
    assert!(thrifty > free + 1.0);
    assert!((later - thrifty).abs() < 1.0 && (free_later - free).abs() < 1.0);
}
