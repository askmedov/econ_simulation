//! Crime: now and then somebody who has had enough robs others. Here the coins
//! they get are taken from homes of their place, a quarter later.

use econ_agents::founding::Founding;
use econ_agents::person::{Person, NOTHING, NO_OFFICE};
use econ_agents::{Conditions, Country, Payment, Settings, StandIn};
use std::collections::{HashMap, HashSet};

fn found(people: usize) -> Country {
    Country::found(people, &Founding::default(), Settings::default(), &Conditions::default(), 1, 4)
}

/// A quarter in which last quarter's robbers get what they took from the homes
/// that hold most: a tenth of what each holds, and `brings` at most for each
/// robber.
fn live_with(country: &mut Country, brings: u32, risk: f32, change: impl Fn(&mut Conditions)) -> u64 {
    let mut conditions = StandIn::default().for_all(country);
    for ((place, answer), c) in country.places.iter().zip(&country.answers).zip(&mut conditions) {
        let mut robbed: Vec<(i64, u32)> = Vec::new();
        let mut seen = HashSet::new();
        for p in place.people.iter().filter(|p| !answer.robbers.contains(&p.id)) {
            if seen.insert(p.home) {
                robbed.push((place.homes[p.home as usize].coins / 10, p.id));
            }
        }
        robbed.sort_unstable_by(|a, b| b.cmp(a));
        let mut robbed = robbed.into_iter();
        for &robber in answer.robbers.iter().filter(|&&id| place.people.iter().any(|p| p.id == id)) {
            let mut got = 0;
            while got < brings as i64 {
                let Some((coins, person)) = robbed.next().filter(|(coins, _)| *coins > 0) else { break };
                let coins = coins.min(brings as i64 - got);
                c.payments.push(Payment { person, coins: -coins, lasting: false });
                got += coins;
            }
            c.payments.push(Payment { person: robber, coins: got, lasting: false });
        }
        (c.crime_brings, c.crime_risk) = (brings, risk);
        change(c);
    }
    country.live_a_quarter(&conditions).robbers
}

fn grown(country: &Country) -> f64 {
    country.places.iter().flat_map(|p| &p.people).filter(|p| p.years(country.quarter) >= 14).count() as f64
}

/// Robbers in a thousand grown people, on average over some years.
fn years(country: &mut Country, n: usize, brings: u32, risk: f32, change: impl Fn(&mut Conditions)) -> f64 {
    let robbers: u64 = (0..4 * n).map(|_| live_with(country, brings, risk, &change)).sum();
    1000.0 * robbers as f64 / (4 * n) as f64 / grown(country)
}

#[test]
fn crime_is_rare_comes_with_bad_times_and_passes_with_them() {
    let mut country = found(100_000);
    assert_eq!(years(&mut country, 5, 0, 0.0, |_| ()), 0.0, "nobody robs unless it is handed in");
    let quiet = years(&mut country, 5, 400, 0.02, |c| c.levy = 0.03);
    let famine = years(&mut country, 2, 400, 0.02, |c| (c.levy, c.food_price) = (0.03, c.food_price * 2));
    let after: Vec<f64> = (0..5).map(|_| years(&mut country, 1, 400, 0.02, |c| c.levy = 0.03)).collect();
    println!("robbers in a thousand: {quiet:.2} in quiet times, {famine:.2} in a famine, then {after:.2?}");
    assert!(quiet < 3.0 && famine > 3.0 * quiet && famine < 100.0 && after[3] < 0.2 * famine);
}

#[test]
fn a_heavy_levy_breeds_robbers_and_a_high_risk_keeps_them_down() {
    let mut country = found(50_000);
    years(&mut country, 3, 0, 0.0, |c| c.levy = 0.2);
    let robbers = |risk: f32, levy: f32| years(&mut country.clone(), 3, 400, risk, |c| c.levy = levy);
    let [safe, usual, risky, light] = [(0.0, 0.2), (0.02, 0.2), (0.3, 0.2), (0.02, 0.0)].map(|(r, l)| robbers(r, l));
    println!("in a thousand under a levy of 20%: {safe:.1} at no risk, {usual:.1}, {risky:.2} at a high one; levy gone {light:.1}");
    assert!(safe >= usual && risky < 0.5 * usual && light < 0.7 * usual && usual > 1.0);
}

#[test]
fn those_who_rob_have_had_enough_and_fear_little() {
    let mut country = found(100_000);
    years(&mut country, 3, 0, 0.0, |c| c.levy = 0.15);
    live_with(&mut country, 400, 0.05, |c| c.levy = 0.15);
    let robbers: HashSet<u32> = country.answers.iter().flat_map(|a| a.robbers.iter().copied()).collect();
    let all: Vec<&Person> = country.places.iter().flat_map(|p| &p.people).collect();
    let (them, others): (Vec<&Person>, Vec<&Person>) = all.into_iter().partition(|p| robbers.contains(&p.id));
    assert!(them.len() > 50, "{}", them.len());
    for p in &them {
        assert!(p.had_enough() >= 0.11 && p.office == NO_OFFICE);
        assert!((16..=49).contains(&p.years(country.quarter - 1)) && p.busy == NOTHING);
    }
    let caution = |of: &[&Person]| of.iter().map(|p| p.caution as f64 / 255.0).sum::<f64>() / of.len() as f64;
    let alike: Vec<&Person> = others.into_iter().filter(|p| p.had_enough() > 0.12).collect();
    println!("caution: {:.2} of robbers, {:.2} of others who have had enough", caution(&them), caution(&alike));
    assert!(caution(&them) < caution(&alike) - 0.03);
}

#[test]
fn who_is_killed_dies_and_is_mourned_and_everybody_else_is_passed_over() {
    let mut country = found(20_000);
    years(&mut country, 2, 0, 0.0, |_| ());
    let mut conditions = StandIn::default().for_all(&country);
    let mut killed = HashMap::new();
    for (number, (place, c)) in country.places.iter().zip(&mut conditions).enumerate() {
        c.killed = place.people.iter().filter(|p| p.id % 20 == 0).map(|p| p.id).collect();
        killed.extend(c.killed.iter().map(|&id| (id, number)));
        // (named twice, and somebody who never lived)
        c.killed.extend([c.killed[0], u32::MAX - 3]);
    }
    let before = country.people();
    let totals = country.live_a_quarter(&conditions);
    assert!(totals.deaths as usize >= killed.len() - 50 && totals.deaths < killed.len() as u64 + 400);
    assert_eq!(country.people(), before + totals.births - totals.deaths);
    let moved = |p: &Person| p.came as i32 == country.quarter - 1;
    let left = country.places.iter().flat_map(|p| &p.people).filter(|p| killed.contains_key(&p.id) && !moved(p));
    assert_eq!(left.count(), 0);
}

#[test]
fn crime_comes_out_the_same_on_any_number_of_cores_and_by_ones_or_eights() {
    let run = |cores: usize, eight: bool| {
        let mut country = found(20_000);
        (country.cores, country.eight) = (cores, eight);
        years(&mut country, 4, 500, 0.01, |c| (c.levy, c.food_price) = (0.2, c.food_price * 2));
        country
    };
    let (one, eight) = (run(1, false), run(4, true));
    assert!(one.answers.iter().any(|a| !a.robbers.is_empty()));
    assert!(one.answers == eight.answers);
    assert!(one.places.iter().zip(&eight.places).all(|(a, b)| a.people == b.people && a.homes == b.homes));
}
