//! Being governed, and governing: levies, grievance, offices, and what life in
//! a place offers.

use econ_agents::founding::Founding;
use econ_agents::person::{Person, CAPTAIN, COUNCIL, GUARD, NO_OFFICE, RULER};
use econ_agents::{Conditions, Country, Settings, StandIn, Totals};
use std::collections::{HashMap, HashSet};

fn found_with(people: usize, settings: Settings) -> Country {
    Country::found(people, &Founding::default(), settings, &Conditions::default(), 1, 4)
}

fn found(people: usize) -> Country {
    found_with(people, Settings::default())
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

fn is_grown(p: &Person, country: &Country) -> bool {
    p.years(country.quarter) >= 15
}

fn average(of: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = of.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / n
}

/// Something about the grown, on average by fifths of what their homes hold a
/// head, the poorest first.
fn by_fifth(country: &Country, of: impl Fn(&Person) -> f64) -> Vec<f64> {
    let mut all: Vec<(f64, f64)> = Vec::new();
    for place in &country.places {
        for p in place.people.iter().filter(|p| is_grown(p, country)) {
            let home = &place.homes[p.home as usize];
            all.push((home.coins as f64 / home.members as f64, of(p)));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.chunks(all.len().div_ceil(5)).map(|fifth| average(fifth.iter().map(|x| x.1))).collect()
}

fn grievance(p: &Person) -> f64 {
    p.grievance as f64 / 255.0
}

#[test]
fn a_levy_takes_its_share_of_all_pay_to_the_farthing() {
    for levy in [0.003f32, 0.05, 0.5, 1.0] {
        let mut taxed = found(20_000);
        let mut free = taxed.clone();
        let (all, left) = (live_with(&mut free, |_, _| ()), live_with(&mut taxed, |_, c| c.levy = levy));
        assert_eq!(left.earned + left.levied, all.earned, "nothing else is lost");
        for answer in &taxed.answers {
            let due = (answer.earned + answer.levied) as f64 * levy as f64;
            assert!((answer.levied as f64 - due).abs() < 1.5, "{} taken, {due} due", answer.levied);
        }
        let earned: i64 = everybody(&taxed).map(|p| p.earned as i64).sum();
        assert!(earned <= left.earned && (levy < 1.0 || earned == 0));
        assert_eq!(free.answers[0].levied, 0);
    }
}

#[test]
fn a_levy_brings_grievance_most_to_the_poor_and_it_fades_once_it_ends() {
    let mut country = found(50_000);
    let before = live(&mut country, 20, |_, _| ());
    assert!(everybody(&country).all(|p| p.grievance == 0), "where nothing is taken there is none");
    let taken = live(&mut country, 12, |_, c| c.levy = 0.1);
    let fifths = by_fifth(&country, grievance);
    println!("grievance {:.3}; by fifths, poorest first: {fifths:.3?}", taken.average_grievance());
    assert!((0.15..0.35).contains(&taken.average_grievance()));
    assert!(fifths.windows(2).all(|two| two[0] > two[1]) && fifths[0] > fifths[4] * 1.3);
    assert!(everybody(&country).all(|p| p.grievance == 0 || p.years(country.quarter) >= 14));
    let told = average(country.places.iter().map(|p| p.usual.grievance as f64));
    assert!((told - taken.average_grievance()).abs() < 0.03, "each place is told its own");
    let satisfied = |t: &Totals| t.average_satisfaction();
    assert!((satisfied(&before) - satisfied(&taken)).abs() < 0.01, "it is no part of satisfaction");
    let after = live(&mut country, 8, |_, _| ()).average_grievance();
    println!("two years after it ended {after:.3}");
    assert!(after < 0.1 * taken.average_grievance());
}

#[test]
fn the_same_levy_is_resented_more_in_a_famine_and_hunger_alone_is_nobodys_fault() {
    let mut country = found(30_000);
    live(&mut country, 20, |_, _| ());
    let after = |levy: f32, dearer: u32| {
        let mut country = country.clone();
        live(&mut country, 6, |_, c| (c.levy, c.food_price) = (levy, c.food_price * dearer)).average_grievance()
    };
    let (levy, both, famine) = (after(0.05, 1), after(0.05, 3), after(0.0, 3));
    println!("a levy of 5%: {levy:.3}, in a famine {both:.3}; a famine alone {famine:.3}");
    assert!(both > 1.5 * levy && famine == 0.0);
}

#[test]
fn people_leave_places_that_take_much_for_those_that_take_less() {
    // How many leave the half of all places that take a tenth, in five years.
    let left = |drives: f32, everywhere: bool| {
        let mut country = found_with(50_000, Settings { grievance_drives: drives, ..Settings::default() });
        live(&mut country, 20, |_, _| ());
        let mut left = 0;
        for _ in 0..20 {
            live_with(&mut country, |number, c| c.levy = if everywhere || number % 3 == 0 { 0.1 } else { 0.0 });
            left += country.answers.iter().step_by(3).map(|a| a.went).sum::<u32>();
        }
        left
    };
    let usual = Settings::default().grievance_drives;
    let (by_pay, by_both) = (left(0.0, false), left(usual, false));
    let everywhere = [0.0, usual].map(|drives| left(drives, true) as f64);
    println!("{by_both} left, and {by_pay} for the pay alone; {everywhere:?} if as much is taken everywhere");
    assert!(by_both * 2 > by_pay * 3, "a grievance makes leaving likelier");
    // (For a quarter, until they hear of it, they think the others free of it.)
    assert!(everywhere[1] < 1.1 * everywhere[0], "where it is no better elsewhere, it doesn't");
}

/// One grown person in ten is given the office.
fn give(country: &mut Country, office: u8) -> HashSet<u32> {
    let quarter = country.quarter;
    let people = country.places.iter_mut().flat_map(|p| &mut p.people);
    let chosen = people.filter(|p| p.id % 10 == 0 && p.years(quarter) >= 20 && p.years(quarter) < 50);
    chosen.map(|p| (p.office = office, p.id).1).collect()
}

#[test]
fn those_in_office_work_less_stand_higher_resent_less_and_leave_less_often() {
    let mut country = found(100_000);
    live(&mut country, 20, |_, _| ());
    let after = |office: u8| {
        let mut country = country.clone();
        let chosen = give(&mut country, office);
        live(&mut country, 4, |_, c| c.levy = 0.05);
        let of = |of: fn(&Person) -> f64| average(everybody(&country).filter(|p| chosen.contains(&p.id)).map(of));
        let now = [of(|p| p.earned as f64), of(|p| p.standing as f64 / 255.0), of(grievance)];
        // (Better pay elsewhere, so that many think of going.)
        let mut went = 0;
        for _ in 0..20 {
            let before: HashMap<u32, usize> = by_place(&country, &chosen);
            live_with(&mut country, |number, c| {
                c.levy = 0.05;
                c.pay = c.pay.map(|pay| if number % 2 == 0 { pay * 1.2 } else { pay });
            });
            let moved = by_place(&country, &chosen).into_iter().filter(|(id, place)| before[id] != *place);
            went += moved.count();
        }
        println!("office {office}: earn {:.0}, stand {:.2}, grievance {:.3}; {went} went", now[0], now[1], now[2]);
        (now, went)
    };
    let ([earn, stand, resent], went) = after(NO_OFFICE);
    for office in [COUNCIL, GUARD, CAPTAIN, RULER] {
        let (now, left) = after(office);
        let share = if office == COUNCIL { 0.8..0.95 } else { 0.4..0.65 };
        assert!(share.contains(&(now[0] / earn)) && now[1] > stand && now[2] < resent * 0.5);
        assert!(left * 10 < went * 8, "{left} in office {office} went, {went} of the others");
    }
}

fn by_place(country: &Country, whom: &HashSet<u32>) -> HashMap<u32, usize> {
    let all = country.places.iter().enumerate().flat_map(|(number, p)| p.people.iter().map(move |p| (p.id, number)));
    all.filter(|(id, _)| whom.contains(id)).collect()
}

#[test]
fn an_office_ends_with_death_or_leaving_and_the_place_is_told() {
    let mut country = found(50_000);
    live(&mut country, 8, |_, _| ());
    let mut ended = [0; 2];
    for _ in 0..12 {
        // (given anew each quarter, to those on the point of leaving too)
        let quarter = country.quarter;
        let people = country.places.iter_mut().flat_map(|p| &mut p.people);
        people.filter(|p| p.years(quarter) >= 16).for_each(|p| p.office = COUNCIL);
        let whole = |country: &Country| -> HashMap<u32, usize> {
            by_place(country, &everybody(country).filter(|p| p.office == COUNCIL).map(|p| p.id).collect())
        };
        let before = whole(&country);
        live_with(&mut country, |number, c| {
            c.pay = c.pay.map(|pay| if number % 2 == 0 { pay * 2.0 } else { pay });
        });
        let after = whole(&country);
        let now: HashSet<u32> = everybody(&country).map(|p| p.id).collect();
        let mut told = 0;
        for (number, answer) in country.answers.iter().enumerate() {
            for left in &answer.left_office {
                assert_eq!((left.person.office, before[&left.person.id]), (COUNCIL, number));
                assert!(!after.contains_key(&left.person.id));
                // (somebody may die where they have just come to)
                assert!(!left.died || !now.contains(&left.person.id));
                ended[left.died as usize] += 1;
                told += 1;
            }
        }
        assert_eq!(before.len() - after.len(), told);
        assert!(after.iter().all(|(id, place)| before[id] == *place));
    }
    println!("{} offices ended with death and {} with leaving", ended[1], ended[0]);
    assert!(ended[0] > 50 && ended[1] > 1000);
}

#[test]
fn a_governed_country_comes_out_the_same_on_any_number_of_cores_and_by_ones_or_eights() {
    let run = |cores: usize, eight: bool| {
        let mut country = found(20_000);
        (country.cores, country.eight) = (cores, eight);
        for quarter in 0..24 {
            if quarter % 8 == 0 {
                let mut offices = (COUNCIL..=RULER).cycle();
                let people = country.places.iter_mut().flat_map(|p| &mut p.people);
                let chosen = people.filter(|p| p.id % 7 == 0 && p.years(quarter) >= 20);
                chosen.for_each(|p| p.office = offices.next().unwrap());
            }
            live_with(&mut country, |number, c| c.levy = (number % 4) as f32 * 0.07);
        }
        let offered: Vec<Vec<f32>> = (0..country.places.len())
            .map(|i| country.prospects(i).under(&Conditions::default(), 0..country.places[i].people.len()))
            .collect();
        (country, offered)
    };
    let (one, offered) = run(1, false);
    let (eight, offered_too) = run(4, true);
    assert!(one.places.iter().zip(&eight.places).all(|(a, b)| a.people == b.people && a.homes == b.homes));
    assert!(one.answers == eight.answers && offered == offered_too);
}

#[test]
fn what_life_offers_is_judged_by_the_life_and_not_by_habit_or_neighbours() {
    let mut country = found(30_000);
    live(&mut country, 20, |_, _| ());
    let place = country.places.iter().position(|p| p.town).unwrap();
    let usual = roomy().for_all(&country)[place].clone();
    let n = country.places[place].people.len();
    let offered = |country: &Country, c: &Conditions| country.prospects(place).under(c, 0..n);
    let was = offered(&country, &usual);
    assert!(was.iter().all(|x| (0.0..=1.0).contains(x)));
    // One of them asked alone says the same.
    for who in [0, 5, n - 1] {
        assert_eq!(country.prospects(place).under(&usual, who..who + 1), [was[who]]);
    }

    let mut others = country.clone();
    let there = &mut others.places[place];
    there.usual = Default::default();
    there.people.iter_mut().for_each(|p| (p.used_security, p.used_standing, p.used_rest) = (1, 60_000, 9));
    assert!(offered(&others, &usual) == was, "what they are used to, and the neighbours, don't count");

    let gain = |change: &dyn Fn(&mut Conditions)| {
        let mut conditions = usual.clone();
        change(&mut conditions);
        let now = offered(&country, &conditions);
        let gains: HashMap<u32, f64> =
            (0..n).map(|i| (country.places[place].people[i].id, (now[i] - was[i]) as f64)).collect();
        let mut only = country.clone();
        only.places.iter_mut().enumerate().filter(|(i, _)| *i != place).for_each(|(_, p)| p.people.clear());
        (average(gains.values().copied()), by_fifth(&only, |p| gains[&p.id]))
    };
    let (levy, fifths) = gain(&|c| c.levy = 0.1);
    println!("a levy of 10%: {levy:+.4}; by fifths, poorest first: {fifths:+.4?}");
    assert!((-0.006..-0.001).contains(&levy) && fifths[0] < 1.4 * fifths[4]);
    // (taken openly or in lower pay, it is as dear)
    let (lower, _) = gain(&|c| c.pay = c.pay.map(|pay| pay * 0.9));
    assert!((levy - lower).abs() < 1e-5);
    let [well, ill, danger, dear] = [
        gain(&|c| c.illness = 0.7).0,
        gain(&|c| c.illness = 2.0).0,
        gain(&|c| c.danger = 0.01).0,
        gain(&|c| c.food_price *= 3).0,
    ];
    println!("illness x0.7 {well:+.4}, x2 {ill:+.4}; danger of 1% {danger:+.4}; food x3 {dear:+.4}");
    assert!(well > 0.004 && ill < -0.015 && danger < -0.01 && dear < ill);
}
