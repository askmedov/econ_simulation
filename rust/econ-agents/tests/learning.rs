//! How people learn and spend their days: school, apprenticeship, work and
//! rest, each choosing for themselves (and parents for their children).

use econ_agents::founding::Founding;
use econ_agents::person::{Person, APPRENTICED, HEALING, STUDYING, TEACHING, TRADES};
use econ_agents::{Answer, Conditions, Country, Settings, StandIn, Totals};
use std::collections::HashMap;

const FARMING: usize = 0;
const CRAFTS: usize = 2;

fn found_with(people: usize, settings: Settings) -> Country {
    Country::found(people, &Founding::default(), settings, &Conditions::default(), 1, 4)
}

fn found(people: usize) -> Country {
    found_with(people, Settings::default())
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

fn answers(country: &Country, of: fn(&Answer) -> i64) -> i64 {
    country.answers.iter().map(of).sum()
}

fn average(of: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = of.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / f64::max(n, 1.0)
}

fn share(of: impl Iterator<Item = bool>) -> f64 {
    average(of.map(|yes| yes as u8 as f64))
}

/// The share of their days people rest, over some quarters.
fn rest(quarters: &[Totals]) -> f64 {
    average(quarters.iter().map(Totals::average_rest))
}

#[test]
fn the_young_study_and_the_old_do_not_and_the_ambitious_and_patient_the_most() {
    let mut country = found(100_000);
    live(&mut country, &StandIn::default(), 20);
    let now = country.quarter;
    let at_school = |from: i32, to: i32| {
        let of = everybody(&country).filter(|p| (from..to).contains(&p.years(now)));
        share(of.map(|p| p.busy == STUDYING))
    };
    let ages = [(0, 7), (7, 10), (10, 14), (14, 25), (25, 40), (40, 100)].map(|(from, to)| at_school(from, to));
    let of_children = |studies: bool, of: fn(&Person) -> u8| {
        let children = everybody(&country).filter(|p| (7..14).contains(&p.years(now)));
        average(children.filter(|p| (p.busy == STUDYING) == studies).map(|p| of(p) as f64 / 255.0))
    };
    let ambition = [true, false].map(|studies| of_children(studies, |p| p.ambition));
    let patience = [true, false].map(|studies| of_children(studies, |p| p.patience));
    println!("at school by age {ages:.3?}; ambition of children there {ambition:.2?}, patience {patience:.2?}");
    assert!(ages[0] == 0.0 && ages[1] + ages[2] > 0.05 && ages[2] > 3.0 * ages[4] && ages[4] >= ages[5]);
    assert!(ambition[0] > ambition[1] + 0.05 && patience[0] > patience[1] + 0.05);
}

#[test]
fn pupils_pay_are_taught_and_learn_to_read_and_there_are_no_more_than_there_are_seats() {
    let run = |fee: u32, pupils_a_teacher: f32| {
        let mut country = found(50_000);
        let mut around = StandIn { pupils_a_teacher, ..StandIn::default() };
        around.usual.school_fee = fee;
        let (mut pupils, mut refused) = (0, 0);
        for _ in 0..16 {
            let before = by_id(&country);
            let conditions = around.for_all(&country);
            country.live_a_quarter(&conditions);
            for (a, c) in country.answers.iter().zip(&conditions) {
                assert!(a.pupils + a.began_to_study <= c.school_room);
                assert_eq!(a.school_fees, a.pupils as i64 * fee as i64);
            }
            for p in everybody(&country) {
                let Some(was) = before.get(&p.id) else { continue };
                assert!(p.schooling == was.schooling || (was.busy == STUDYING && p.schooling == was.schooling + 1));
                assert_eq!(p.reads, was.reads || p.schooling >= 8);
            }
            pupils += answers(&country, |a| a.pupils as i64);
            refused += answers(&country, |a| a.parents_refused as i64);
        }
        println!("fee {fee}, {pupils_a_teacher} seats a teacher: {pupils} quarters taught, parents refused {refused}");
        pupils
    };
    let (usual, dear, few, none) = (run(20, 10.0), run(100, 10.0), run(20, 0.2), run(20, 0.0));
    assert!(usual > 1000 && dear < usual / 2 && few < usual * 3 / 4 && none == 0);
}

#[test]
fn children_are_apprenticed_where_there_is_room_and_start_out_with_what_they_have_learned() {
    let mut country = found(100_000);
    live(&mut country, &StandIn::default(), 12);
    let (mut into, mut grown_up) = ([0; TRADES], 0);
    for _ in 0..12 {
        let before = by_id(&country);
        let conditions = StandIn::default().for_all(&country);
        country.live_a_quarter(&conditions);
        for (a, c) in country.answers.iter().zip(&conditions) {
            for t in 0..TRADES {
                assert!(a.got_in[t] + a.apprenticed[t] <= c.openings[t]);
                into[t] += a.apprenticed[t];
            }
        }
        for p in everybody(&country) {
            let Some(was) = before.get(&p.id) else { continue };
            if was.busy == APPRENTICED && p.busy != APPRENTICED && p.came as i32 != country.quarter - 1 {
                assert!(p.years(country.quarter) == 14 && p.trade == was.trade && p.since == was.since);
                grown_up += 1;
            }
        }
    }
    println!("apprenticed in three years {into:?}, {grown_up} came of age");
    assert!(into[FARMING] == 0 && into[CRAFTS] > 0 && into[HEALING] > 0 && grown_up > 30);
}

#[test]
fn trades_keep_their_numbers_though_nobody_is_born_to_them() {
    let mut country = found(100_000);
    let of = |country: &Country| {
        let sum = |t: usize| country.places.iter().map(|p| p.workers[t]).sum::<u32>() as f64;
        let all = (0..TRADES).map(sum).sum::<f64>();
        std::array::from_fn::<f64, TRADES, _>(|t| sum(t) / all)
    };
    live(&mut country, &StandIn::default(), 40);
    let early = of(&country);
    live(&mut country, &StandIn::default(), 160);
    let late = of(&country);
    println!("after ten years {early:.3?}, after fifty {late:.3?}");
    assert!(late[CRAFTS] > 0.12 && late[CRAFTS] > 0.8 * early[CRAFTS]);
    assert!(late[HEALING] > 0.015 && late[TEACHING] > 0.015);
}

#[test]
fn people_work_more_in_hard_times() {
    let run = |food: u32, pay: f32, quarters: usize| {
        let mut country = found(50_000);
        live(&mut country, &StandIn::default(), 20);
        let mut around = StandIn::default();
        around.usual.food_price *= food;
        around.usual.pay = around.usual.pay.map(|x| x * pay);
        rest(&live(&mut country, &around, quarters)[quarters - 8..])
    };
    let (usual, dear) = (run(1, 1.0, 12), run(3, 1.0, 12));
    println!("they rest {usual:.3} of their days, {dear:.3} when food is dear");
    println!("15 years on {:.3}, and {:.3} when pay is up by half", run(1, 1.0, 60), run(1, 1.5, 60));
    assert!((0.25..0.38).contains(&usual));
    assert!(dear < usual - 0.03);
}

#[test]
fn a_quarters_days_go_to_work_rest_and_school() {
    // One who studies or rests more is paid for so much less.
    let mut country = found(20_000);
    let farmer = |p: &Person| p.trade as usize == FARMING && p.years(0) >= 20;
    for p in country.places.iter_mut().flat_map(|p| &mut p.people).filter(|p| farmer(p)) {
        (p.schooling, p.health, p.since) = (0, u16::MAX, -40);
        match p.id % 3 {
            0 => p.rests = 153, // three fifths
            1 => p.busy = STUDYING,
            _ => (),
        }
    }
    let before = by_id(&country);
    live(&mut country, &StandIn::alike(), 1);
    let earned = |which: u32| {
        let of = everybody(&country).filter(|p| before.get(&p.id).is_some_and(farmer) && p.id % 3 == which);
        average(of.map(|p| p.earned as f64))
    };
    let (rests, studies, usual) = (earned(0), earned(1), earned(2));
    println!("one who rests much earns {rests:.0}, one at school {studies:.0}, the others {usual:.0}");
    assert!((rests / usual - 0.4 / 0.7).abs() < 0.02 && (studies / usual - 0.4 / 0.7).abs() < 0.02);
}

#[test]
fn parents_do_not_pay_for_school_when_the_home_can_ill_afford_it() {
    // Those who never object, and those who do at the least loss.
    let run = |objects: f32| {
        let mut country = found_with(50_000, Settings { objects, ..Settings::default() });
        let (mut pupils, mut refused) = (0, 0);
        for _ in 0..12 {
            live(&mut country, &StandIn::alike(), 1);
            pupils += answers(&country, |a| a.pupils as i64);
            refused += answers(&country, |a| a.parents_refused as i64);
        }
        println!("objecting at {objects}: {pupils} quarters taught, {refused} refusals");
        (pupils, refused)
    };
    let (never, always) = (run(1000.0), run(-1000.0));
    assert!(never.1 <= 5 && always.1 > 100 && always.0 < never.0 / 2);
}
