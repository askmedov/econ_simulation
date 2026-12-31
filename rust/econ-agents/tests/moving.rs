//! How people move: what must come out of each choosing for themselves, and
//! couples agreeing.

use econ_agents::founding::Founding;
use econ_agents::person::{Person, NOBODY};
use econ_agents::{Conditions, Country, Settings, StandIn, Totals};
use std::collections::HashMap;

fn found_with(people: usize, settings: Settings) -> Country {
    Country::found(people, &Founding::default(), settings, &Conditions::default(), 1, 4)
}

fn found(people: usize) -> Country {
    found_with(people, Settings::default())
}

/// Every place alike, with homes to be had in all.
fn even() -> StandIn {
    StandIn { uneven: 0.0, town_pay: 0.0, town_food: 0.0, takes_in: 1.0, room: 2.0, ..StandIn::default() }
}

/// Lives a quarter after `change` has been made to what is handed in for each
/// place.
fn live_with(country: &mut Country, around: &StandIn, change: impl Fn(usize, &mut Conditions)) -> Totals {
    let mut conditions = around.for_all(country);
    conditions.iter_mut().enumerate().for_each(|(number, c)| change(number, c));
    country.live_a_quarter(&conditions)
}

fn live(country: &mut Country, around: &StandIn, quarters: usize) -> Vec<Totals> {
    (0..quarters).map(|_| live_with(country, around, |_, _| ())).collect()
}

/// Everybody by their number, with the place they live in.
fn by_id(country: &Country) -> HashMap<u32, (usize, Person)> {
    let of = |(number, place): (usize, &econ_agents::Place)| {
        place.people.iter().map(move |p| (p.id, (number, *p))).collect::<Vec<_>>()
    };
    country.places.iter().enumerate().flat_map(of).collect()
}

/// Whether they moved as the last quarter began. (The newborn have been in
/// their place since they were born.)
fn just_moved(p: &Person, country: &Country) -> bool {
    p.came as i32 == country.quarter - 1 && p.born < p.came
}

fn average(of: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = of.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / f64::max(n, 1.0)
}

fn decisive(p: &Person) -> f64 {
    p.decisiveness as f64 / 255.0
}

/// Grown people of place `from`, and in which quarter each left it, while
/// `change` holds.
fn when_they_left(
    country: &mut Country,
    from: usize,
    quarters: usize,
    change: impl Fn(usize, &mut Conditions),
) -> Vec<(Person, Option<usize>)> {
    let mut people: HashMap<u32, (Person, Option<usize>)> =
        country.places[from].people.iter().map(|p| (p.id, (*p, None))).collect();
    people.retain(|_, (p, _)| p.years(country.quarter) >= 14);
    for quarter in 0..quarters {
        live_with(country, &even(), &change);
        for (id, (place, _)) in by_id(country) {
            if let Some((_, left)) = people.get_mut(&id) {
                if place != from && left.is_none() {
                    *left = Some(quarter);
                }
            }
        }
    }
    people.into_values().collect()
}

#[test]
fn everybody_who_leaves_arrives_with_their_family_and_their_coins() {
    let mut country = found(30_000);
    let (mut moved, mut couples, mut alone, mut refused) = (0, 0, 0, 0);
    // Homes to be had, and how many asked, the quarter before.
    let (mut homes_there, mut asked) = (vec![0; country.places.len()], 0);
    for _ in 0..24 {
        let before = by_id(&country);
        let conditions = StandIn::default().for_all(&country);
        let totals = country.live_a_quarter(&conditions);
        let sum = |of: fn(&econ_agents::Answer) -> i64| country.answers.iter().map(of).sum::<i64>();
        assert_eq!(sum(|a| a.went as i64), sum(|a| a.came as i64));
        assert_eq!(sum(|a| a.took_along), sum(|a| a.brought));
        assert_eq!(sum(|a| a.went as i64) as u64, totals.moved);
        let now = by_id(&country);
        let (mut went, mut came) = (vec![0; conditions.len()], vec![0; conditions.len()]);
        let mut homes = vec![std::collections::HashSet::new(); conditions.len()];
        for (id, (place, p)) in &now {
            let Some((was, _)) = before.get(id) else { continue };
            if place == was {
                continue;
            }
            (went[*was], came[*place], moved) = (went[*was] + 1, came[*place] + 1, moved + 1);
            homes[*place].insert(p.home);
            assert_eq!((p.mind, p.urge, p.came as i32), (0, 0, country.quarter - 1));
            if p.spouse != NOBODY {
                couples += 1;
                assert_eq!((now[&p.spouse].0, now[&p.spouse].1.home), (*place, p.home));
            } else if p.years(country.quarter - 1) < 14 {
                let grown = country.places[*place].people.iter().filter(|q| q.home == p.home);
                assert!(grown.filter(|q| q.years(country.quarter - 1) >= 14).count() > 0, "a child went alone");
            } else {
                alone += 1;
            }
        }
        for (number, a) in country.answers.iter().enumerate() {
            // (a child born this quarter isn't in `before`)
            assert!(a.went >= went[number] && a.came >= came[number]);
            assert!(homes[number].len() as u32 <= homes_there[number], "more came than there are homes");
        }
        refused += asked - homes.iter().map(|h| h.len()).sum::<usize>();
        homes_there = conditions.iter().map(|c| c.homes).collect();
        asked = country.answers.iter().map(|a| a.wanted_to_go as usize).sum();
    }
    println!("{moved} moved: {couples} married, {alone} single; {refused} times no home was to be had");
    assert!(couples > 100 && alone > 100 && refused > 10);
}

#[test]
fn where_no_home_is_to_be_had_nobody_moves_and_where_all_is_alike_few_do() {
    let mut country = found(50_000);
    let closed = StandIn { room: 0.0, ..StandIn::default() };
    assert_eq!(live(&mut country, &closed, 12).iter().map(|t| t.moved).sum::<u64>(), 0);
    let mut country = found(50_000);
    live(&mut country, &even(), 12);
    let share = average(live(&mut country, &even(), 12).iter().map(|t| t.moved as f64 / t.people as f64));
    println!("where all is alike {:.3}% move a quarter", share * 100.0);
    assert!(share < 0.002);
}

#[test]
fn when_pay_in_a_place_falls_people_leave_it_over_some_quarters_the_decisive_first() {
    let mut country = found(30_000);
    live(&mut country, &even(), 12);
    let town = country.places.iter().position(|p| p.town).unwrap();
    let people = when_they_left(&mut country, town, 20, |number, c| {
        if number == town {
            c.pay = c.pay.map(|pay| pay * 0.4);
        }
    });
    let mut left = [0; 20];
    people.iter().filter_map(|p| p.1).for_each(|quarter| left[quarter] += 1);
    println!("of {} grown people there left by quarter {left:?}", people.len());
    let all: usize = left.iter().sum();
    assert!(all * 10 > people.len() * 3, "many leave");
    assert!(*left.iter().max().unwrap() * 2 < all && left[0] * 10 < all, "but not all at once");
    let of = |from: usize, to: usize| {
        average(people.iter().filter(|p| p.1.is_some_and(|q| (from..to).contains(&q))).map(|p| decisive(&p.0)))
    };
    let stayed = average(people.iter().filter(|p| p.1.is_none()).map(|p| decisive(&p.0)));
    println!("decisiveness of those who left early {:.2}, late {:.2}, not at all {stayed:.2}", of(0, 4), of(6, 20));
    let attached =
        |gone: bool| average(people.iter().filter(|p| p.1.is_some() == gone).map(|p| p.0.attachment as f64 / 255.0));
    println!("attachment of those who left {:.2}, of those who stayed {:.2}", attached(true), attached(false));
    assert!(of(0, 4) > of(6, 20) + 0.05 && of(6, 20) > stayed);
    assert!(attached(true) < attached(false));
}

#[test]
fn a_village_that_does_well_draws_people_in_over_several_quarters() {
    let mut country = found(30_000);
    live(&mut country, &even(), 12);
    let village = country.places.iter().position(|p| !p.town).unwrap() + 10;
    let around = StandIn { room: 10.0, ..even() };
    let start = country.places[village].people.len();
    let came: Vec<u32> = (0..20)
        .map(|_| {
            live_with(&mut country, &around, |number, c| {
                if number == village {
                    c.pay = c.pay.map(|pay| pay * 2.0);
                }
            });
            country.answers[village].came
        })
        .collect();
    println!("to a village of {start} came {came:?}");
    let all: u32 = came.iter().sum();
    assert!(all as usize * 5 > start, "it draws people");
    assert!(came[..2].iter().sum::<u32>() * 20 < all && came.iter().max().unwrap() * 4 < all, "but not all at once");
}

#[test]
fn a_wife_or_husband_can_keep_the_other_from_moving() {
    // (nobody marries here, or some who came single would be counted as married)
    let moves = |objects: f32| {
        let mut country = found_with(50_000, Settings { objects, step_marrying: 1e9, ..Settings::default() });
        let (mut married, mut single, mut objected) = (0, 0, 0);
        for _ in 0..8 {
            live(&mut country, &StandIn::default(), 1);
            objected += country.answers.iter().map(|a| a.objected).sum::<u32>();
            for p in country.places.iter().flat_map(|p| &p.people) {
                if just_moved(p, &country) && p.years(country.quarter) >= 14 {
                    *if p.spouse == NOBODY { &mut single } else { &mut married } += 1;
                }
            }
        }
        println!("objecting at {objects}: {married} married and {single} single people moved, {objected} objected");
        (married, single, objected)
    };
    // One who always objects, as usual, and one who never does.
    let (always, usual, never) = (moves(-1000.0), moves(Settings::default().objects), moves(1000.0));
    assert!(always.0 == 0 && always.1 > 0 && always.2 > 0);
    assert!(usual.2 > 0 && usual.0 > 0 && usual.0 < never.0);
    assert_eq!(never.2, 0);
}

#[test]
fn when_food_is_dear_for_a_year_many_more_move_and_the_best_off_least() {
    // (Not the poorest most: they need it more, but must pay the journey.)
    let mut country = found(100_000);
    let around = StandIn::default();
    live(&mut country, &around, 20);
    let before = live(&mut country, &around, 4).iter().map(|t| t.moved).sum::<u64>();
    // Everybody by what their home held a head, the poorest fifth first.
    let held = |place: &econ_agents::Place, p: &Person| {
        let home = &place.homes[p.home as usize];
        home.coins as f64 / home.members as f64
    };
    let mut by_held: Vec<(f64, u32)> =
        country.places.iter().flat_map(|place| place.people.iter().map(move |p| (held(place, p), p.id))).collect();
    by_held.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let n = by_held.len();
    let fifth_of: HashMap<u32, usize> = by_held.iter().enumerate().map(|(i, (_, id))| (*id, i * 5 / n)).collect();
    let mut gone = [[0; 5]; 4];
    let mut all = 0;
    for gone in &mut gone {
        all += live_with(&mut country, &around, |_, c| c.food_price *= 3).moved;
        for p in country.places.iter().flat_map(|p| &p.people).filter(|p| just_moved(p, &country)) {
            if let Some(&fifth) = fifth_of.get(&p.id) {
                gone[fifth] += 1;
            }
        }
    }
    println!("{before} moved the year before, {all} in the dear one; each quarter by fifths, poorest first: {gone:?}");
    assert!(all > before * 2);
    let of = |fifth: usize| gone.iter().map(|g| g[fifth]).sum::<u32>();
    assert!((0..4).all(|fifth| of(fifth) > of(4)));
}

#[test]
fn people_go_to_where_the_land_is_better() {
    let mut country = found(100_000);
    let around = StandIn::default();
    let mut net = vec![0i64; country.places.len()];
    for _ in 0..24 {
        live(&mut country, &around, 1);
        net.iter_mut().zip(&country.answers).for_each(|(net, a)| *net += a.came as i64 - a.went as i64);
    }
    let villages = |good: bool| {
        let of = (0..net.len()).filter(|&i| !country.places[i].town && (around.land(i) > 1.0) == good);
        of.map(|i| net[i]).sum::<i64>()
    };
    println!("villages on good land gained {}, those on poor land {}", villages(true), villages(false));
    assert!(villages(true) > 200 && villages(false) < -200);
}

#[test]
fn a_country_left_alone_settles_and_does_not_swing_back_and_forth() {
    let mut country = found(100_000);
    let around = StandIn::default();
    live(&mut country, &around, 24);
    let start: Vec<f64> = country.places.iter().map(|p| p.people.len() as f64).collect();
    let mut net: Vec<Vec<f64>> = vec![Vec::new(); country.places.len()];
    let mut times: HashMap<u32, u32> = HashMap::new();
    let mut moved = 0;
    for _ in 0..24 {
        moved += live(&mut country, &around, 1)[0].moved;
        for (net, a) in net.iter_mut().zip(&country.answers) {
            net.push(a.came as f64 - a.went as f64);
        }
        for p in country.places.iter().flat_map(|p| &p.people).filter(|p| just_moved(p, &country)) {
            *times.entry(p.id).or_default() += 1;
        }
    }
    // Whether a quarter's coming and going is made undone the next.
    let next: f64 = net.iter().flat_map(|n| n.windows(2)).map(|w| w[0] * w[1]).sum();
    let same: f64 = net.iter().flatten().map(|n| n * n).sum();
    let again = times.values().filter(|&&n| n > 2).count() as f64 / times.len() as f64;
    let most = net.iter().zip(&start).map(|(n, s)| n.iter().sum::<f64>().abs() / s).fold(0.0, f64::max);
    println!(
        "{moved} moves by {} people, {:.1}% of them more than twice in six years; one quarter against the next {:.2}; \
         the most a place gained or lost {:.0}%",
        times.len(),
        again * 100.0,
        next / same,
        most * 100.0
    );
    assert!(next / same > -0.2);
    assert!(again < 0.05);
}
