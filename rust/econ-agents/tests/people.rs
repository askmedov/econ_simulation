//! What must hold of the people, whatever the numbers in the settings.

use econ_agents::founding::Founding;
use econ_agents::person::{APPRENTICED, FINE, NOBODY, STUDYING, TEACHING, TRADES};
use econ_agents::settings::{Tables, OLDEST};
use econ_agents::{Conditions, Country, Person, Settings, StandIn, Totals};
use std::collections::{HashMap, HashSet};

fn found(people: usize, settings: Settings, cores: usize) -> Country {
    Country::found(people, &Founding::default(), settings, &Conditions::default(), 1, cores)
}

/// The stand-in with other prices, pay or illness.
fn with(usual: Conditions) -> StandIn {
    StandIn { usual, ..StandIn::default() }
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

/// Checks each place's people, homes and families against each other.
fn check(country: &Country) {
    let from = country.settings().grown * 4;
    // (ages are as of the quarter just lived)
    let quarter = (country.quarter - 1).max(0);
    let mut ids = HashSet::new();
    for place in &country.places {
        let by_id: HashMap<u32, &Person> = place.people.iter().map(|p| (p.id, p)).collect();

        let mut members = vec![(0u16, 0u16); place.homes.len()];
        let mut children: HashMap<u32, u32> = HashMap::new();
        for p in &place.people {
            assert!(p.id != NOBODY && ids.insert(p.id), "{} is there twice", p.id);
            let grown = p.age(quarter) >= from;
            members[p.home as usize].0 += 1;
            members[p.home as usize].1 += grown as u16;
            assert!(p.busy != APPRENTICED || (!grown && p.years(quarter) >= 12));
            assert!(p.busy != STUDYING || p.years(quarter) >= 7);
            assert!(p.trade as usize != TEACHING || p.reads || !grown);
            for parent in [p.mother, p.father] {
                *children.entry(parent).or_default() += 1;
            }
            if p.spouse != NOBODY {
                let spouse = by_id[&p.spouse];
                assert!(spouse.spouse == p.id && spouse.home == p.home && spouse.female != p.female);
            }
        }
        for p in &place.people {
            assert_eq!(p.children as u32, children.get(&p.id).copied().unwrap_or(0), "children of {p:?}");
        }
        let grown = |p: &&Person| p.age(quarter) >= from;
        for (trade, &n) in place.workers.iter().enumerate() {
            assert_eq!(n as usize, place.people.iter().filter(grown).filter(|p| p.trade as usize == trade).count());
        }
        for (trade, &n) in place.apprentices.iter().enumerate() {
            // (those who will be grown next quarter hold a place already)
            let last = |p: &Person| p.age(quarter) == from - 1 && p.trade != 0;
            let learn = |p: &&Person| (p.busy == APPRENTICED || last(p)) && p.trade as usize == trade;
            // (at the founding nobody has been taken on yet)
            // (and so do the grown on their way here)
            let coming =
                place.coming().filter(|p| trade != 0 && p.age(quarter + 1) >= from && p.trade as usize == trade);
            assert!(country.quarter == 0 || n as usize == place.people.iter().filter(learn).count() + coming.count());
        }
        assert!(place.people.iter().all(|p| p.came as i32 <= country.quarter));
        let anybody_grown = members.iter().any(|m| m.1 > 0);
        for (home, (all, grown)) in place.homes.iter().zip(members) {
            assert_eq!((home.members, home.grown), (all, grown));
            assert!(home.coins >= 0);
            assert!(all > 0 || (home.coins == 0 && home.food == 0 && home.goods == 0), "an empty home holds something");
            assert!(all == 0 || grown > 0 || !anybody_grown, "children live alone");
        }
    }
}

#[test]
fn every_person_family_and_coin_is_accounted_for() {
    let mut country = found(20_000, Settings::default(), 2);
    assert_eq!(country.people(), 20_000);
    check(&country);
    for _ in 0..80 {
        let (people, coins, food) = (country.people(), country.coins(), held_food(&country));
        let quarter = live(&mut country, &StandIn::default(), 1).remove(0);
        check(&country);
        assert_eq!(country.people(), everybody(&country).count() as u64);
        assert_eq!(country.people(), people + quarter.births - quarter.deaths);
        assert_eq!(quarter.deaths, quarter.deaths_by_age.iter().sum::<u64>());
        let held: i64 = country.places.iter().map(|p| p.coins()).sum();
        assert_eq!(country.coins(), held);
        assert_eq!(held, coins + quarter.earned - quarter.spent - quarter.unclaimed_coins);
        let bought: u64 = country.answers.iter().map(|a| a.food_bought).sum();
        assert!(held_food(&country) <= food + bought, "food can only have been held or bought");
    }
}

fn held_food(country: &Country) -> u64 {
    country.places.iter().map(|p| p.food()).sum()
}

#[test]
fn a_run_comes_out_the_same_on_any_number_of_cores_and_by_ones_or_eights() {
    let run = |cores: usize, eight: bool| {
        let mut country = found(30_000, Settings::default(), cores);
        country.eight &= eight;
        let mut totals = live(&mut country, &StandIn::default(), 20);
        // (hard times as well, so that the rules for them are run)
        totals.extend(live(
            &mut country,
            &with(Conditions { food_price: 240, illness: 3.0, ..Conditions::default() }),
            8,
        ));
        (totals, country)
    };
    let (totals, country) = run(1, true);
    assert!(totals.iter().map(|t| t.weddings).sum::<u64>() > 500);
    assert!(totals.iter().map(|t| t.moved).sum::<u64>() > 1000 && totals.iter().any(|t| t.changed_trade > 0));
    for (cores, eight) in [(4, true), (1, false), (3, false)] {
        let (other_totals, other) = run(cores, eight);
        assert!(totals == other_totals, "totals differ with {cores} cores, eight: {eight}");
        for (a, b) in country.places.iter().zip(&other.places) {
            assert!(a.people == b.people && a.homes == b.homes, "people differ with {cores} cores, eight: {eight}");
        }
    }
}

#[test]
fn another_seed_gives_another_run() {
    let run = |seed| {
        let conditions = Conditions::default();
        let mut country = Country::found(5000, &Founding::default(), Settings::default(), &conditions, seed, 1);
        live(&mut country, &with(conditions), 8)
    };
    assert!(run(1) == run(1));
    assert!(run(1) != run(2));
}

#[test]
fn in_ordinary_conditions_people_die_at_each_age_as_the_table_says() {
    let settings = Settings::default();
    let tables = Tables::new(&settings);
    let mut country = found(400_000, settings, 4);
    let bands = [0, 1, 5, 15, 25, 40, 50, 60, 70, 80, OLDEST + 1];
    let (mut expected, mut died) = (vec![0.0f64; bands.len() - 1], vec![0.0f64; bands.len() - 1]);
    let band = |years: usize| bands.iter().rposition(|&b| b <= years).unwrap();
    live(&mut country, &StandIn::default(), 8);
    for _ in 0..12 {
        for p in everybody(&country) {
            let years = p.years(country.quarter) as usize;
            expected[band(years)] += tables.death[years] as f64;
        }
        let quarter = live(&mut country, &StandIn::default(), 1).remove(0);
        for (years, &n) in quarter.deaths_by_age.iter().enumerate() {
            died[band(years)] += n as f64;
        }
    }
    for i in 0..expected.len() {
        println!(
            "from {:>3}: {:>6.0} died, {:>6.0} expected, {:.3}",
            bands[i],
            died[i],
            expected[i],
            died[i] / expected[i]
        );
    }
    let all = died.iter().sum::<f64>() / expected.iter().sum::<f64>();
    println!("all: {all:.3}");
    assert!((all - 1.0).abs() < 0.03, "{all:.3} of the deaths expected");
    for i in 0..expected.len() {
        let ratio = died[i] / expected[i];
        // (a tenth, and room for chance where few die)
        assert!((ratio - 1.0).abs() < 0.1 + 3.0 / expected[i].sqrt(), "from {}: {ratio:.3}", bands[i]);
    }
}

#[test]
fn of_those_born_as_many_live_a_year_as_the_table_says() {
    let mut country = found(400_000, Settings::default(), 4);
    live(&mut country, &StandIn::default(), 4);
    let born = live(&mut country, &StandIn::default(), 1)[0].births as f64;
    let day = country.quarter;
    live(&mut country, &StandIn::default(), 4);
    let alive = everybody(&country).filter(|p| p.born as i32 == day).count() as f64;
    println!("{:.3} of {born} lived a year", alive / born);
    assert!((alive / born - 0.72).abs() < 0.03);
}

#[test]
fn wives_who_never_hold_back_have_children_about_as_often_as_set_and_nobody_else_does() {
    let settings = Settings { step_child: 1e9, ..Settings::default() };
    let tables = Tables::new(&settings);
    let mut country = found(200_000, settings, 4);
    let (mut expected, mut born) = (0.0, 0.0);
    for _ in 0..8 {
        for p in everybody(&country).filter(|p| p.female && p.spouse != NOBODY) {
            expected += tables.birth[p.years(country.quarter) as usize] as f64;
        }
        born += live(&mut country, &StandIn::default(), 1)[0].births as f64;
    }
    println!("{born} born, {expected:.0} expected of wives in good health");
    assert!(born < expected && born > 0.9 * expected);
    let last = country.quarter - 1;
    let mothers: HashSet<u32> = everybody(&country).filter(|p| p.born as i32 == last + 1).map(|p| p.mother).collect();
    assert!(mothers.len() > 100);
    let mut spouses = everybody(&country).filter(|p| mothers.contains(&p.id));
    assert!(spouses.all(|p| p.female && (15..46).contains(&p.years(last)) && p.children > 0));
}

#[test]
fn children_take_after_both_parents_and_take_up_the_trade_of_one() {
    let mut country = found(50_000, Settings::default(), 4);
    let mut families: Vec<(Person, Person, Person)> = Vec::new();
    for _ in 0..8 {
        let before: HashMap<u32, Person> = everybody(&country).map(|p| (p.id, *p)).collect();
        live(&mut country, &StandIn::default(), 1);
        let newborn = everybody(&country).filter(|p| p.born as i32 == country.quarter);
        families.extend(newborn.map(|c| (*c, before[&c.mother], before[&c.father])));
    }
    assert!(families.len() > 3000);
    let differ = (Settings::default().traits_differ * 255.0) as i32 + 1;
    let girls = families.iter().filter(|f| f.0.female).count() as f64 / families.len() as f64;
    assert!((girls - 0.5).abs() < 0.03, "{girls} are girls");
    for (child, mother, father) in &families {
        assert_eq!(child.trade, if child.female { mother.trade } else { father.trade });
        for t in 0..6 {
            let middle = (mother.traits()[t] as i32 + father.traits()[t] as i32) / 2;
            assert!((child.traits()[t] as i32 - middle).abs() <= differ);
        }
    }
}

/// The averages of one quarter: health and satisfaction.
fn wellbeing(t: &Totals) -> (f64, f64) {
    (t.average_health(), t.average_satisfaction())
}

#[test]
fn a_hungry_quarter_lowers_health_and_satisfaction_and_better_times_mend_them() {
    let mut country = found(50_000, Settings::default(), 4);
    let nothing = Conditions { pay: [0.0; TRADES], food_price: 1_000_000, ..Conditions::default() };
    let before = live(&mut country, &StandIn::default(), 4).pop().unwrap();
    // (the first quarter is eaten through from the store, for most)
    let hungry = live(&mut country, &with(nothing), 3);
    let (was, now) = (wellbeing(&before), wellbeing(&hungry[2]));
    println!("before {was:?}, hungry {now:?}");
    assert!(before.hungry * 100 < before.people);
    assert!(hungry[2].hungry * 10 > hungry[2].people * 9);
    assert!(now.0 < was.0 * 0.5 && now.1 < was.1 * 0.2);
    assert!(hungry[2].deaths > before.deaths * 3, "{} died, {} before", hungry[2].deaths, before.deaths);
    assert!(hungry[2].births < before.births / 2);
    let after = live(&mut country, &StandIn::default(), 6).pop().unwrap();
    assert!(after.average_health() > was.0 * 0.95);
    check(&country);
}

#[test]
fn what_happens_in_one_place_leaves_the_others_as_they_were() {
    // (while nobody can move)
    let run = |dear: Option<usize>| {
        let mut country = found(10_000, Settings::default(), 2);
        for _ in 0..4 {
            let mut conditions = StandIn::alike().for_all(&country);
            if let Some(place) = dear {
                conditions[place].food_price *= 4;
            }
            country.live_a_quarter(&conditions);
        }
        country
    };
    let (even, dear) = (run(None), run(Some(3)));
    for (i, (a, b)) in even.places.iter().zip(&dear.places).enumerate() {
        // (all but the numbers children got, which are handed out in turn)
        let grown = |p: &econ_agents::Place| p.people.iter().filter(|p| p.born < 0).copied().collect::<Vec<_>>();
        assert_eq!(grown(a) == grown(b), i != 3, "place {i}");
    }
}

#[test]
fn more_pay_than_others_satisfies_and_a_little_less_as_people_get_used_to_it() {
    // (nobody is born, dies, moves or changes trade, so that the same people are
    // compared throughout)
    let still = Settings { deaths: vec![(0, 0.0)], births: vec![(0, 0.0)], ..Settings::default() };
    let craftsmen = |raise: f32| {
        let mut country = found(30_000, still.clone(), 4);
        let mut around = StandIn { jobs: [0.0; TRADES], ..StandIn::alike() };
        live(&mut country, &around, 40);
        around.usual.pay[2] *= raise;
        let satisfied = |country: &Country| {
            let of = everybody(country).filter(|p| p.trade == 2 && p.years(country.quarter) >= 25);
            let (sum, n) = of.fold((0.0, 0), |(sum, n), p| (sum + p.satisfaction as f64 / FINE as f64, n + 1));
            sum / n as f64
        };
        (0..40)
            .map(|_| {
                live(&mut country, &around, 1);
                satisfied(&country)
            })
            .collect::<Vec<_>>()
    };
    let gain: Vec<f64> = craftsmen(1.0).iter().zip(craftsmen(1.5)).map(|(same, raised)| raised - same).collect();
    println!("{gain:.4?}");
    let most = gain.iter().copied().fold(0.0, f64::max);
    assert!(gain[0] > 0.005 && most > 0.008);
    // What sets them apart from their neighbours goes on satisfying.
    assert!(gain[39] < most * 0.96 && gain[39] > most * 0.3);
}

#[test]
fn twice_the_illness_makes_twice_as_many_ill() {
    let mut country = found(100_000, Settings::default(), 4);
    let usual = live(&mut country, &StandIn::default(), 1).remove(0);
    let worse = live(&mut country, &with(Conditions { illness: 2.0, ..Conditions::default() }), 1).remove(0);
    let share = |t: &Totals| t.ill as f64 / t.people as f64;
    let ratio = share(&worse) / share(&usual);
    assert!((ratio - 2.0).abs() < 0.15, "{ratio}");
    assert!((share(&usual) - 0.066).abs() < 0.005, "{}", share(&usual));
}

#[test]
fn a_place_grows_well_past_the_size_it_was_founded_with() {
    let mut settings = Settings { deaths: vec![(0, 0.0)], step_child: 1e9, ..Settings::default() };
    settings.births.iter_mut().for_each(|b| b.1 = if b.1 > 0.0 { 0.6 } else { 0.0 });
    let founding = Founding { town: 500, ..Founding::default() };
    let mut country = Country::found(5000, &founding, settings, &Conditions::default(), 1, 2);
    live(&mut country, &StandIn::default(), 48);
    println!("{} people", country.people());
    assert!(country.people() > 8000);
    check(&country);
}

#[test]
fn a_place_can_die_out() {
    let settings = Settings { deaths: vec![(0, 0.999)], ..Settings::default() };
    let mut country = found(2000, settings, 2);
    let totals = live(&mut country, &StandIn::default(), 40);
    check(&country);
    assert_eq!(country.people(), 0);
    assert_eq!(country.coins(), 0);
    assert!(totals.iter().map(|t| t.unclaimed_coins).sum::<i64>() > 0);
}

#[test]
fn every_share_stays_a_share_in_good_times_and_bad() {
    let mut country = found(20_000, Settings::default(), 4);
    for (pay, food_price) in [(1.0, 60), (100.0, 1), (0.0, 60), (0.1, 0), (1.0, 60)] {
        let usual = Conditions::default();
        let conditions = Conditions { pay: usual.pay.map(|p| p * pay), food_price, ..usual };
        live(&mut country, &with(conditions), 6);
        check(&country);
        for p in everybody(&country) {
            // The overall figure can't be more than either need it is built on.
            assert!(p.satisfaction <= p.health.saturating_add(1), "{p:?}");
            assert!(p.satisfaction as f32 / FINE <= p.provided as f32 / 255.0 + 0.003, "{p:?}");
        }
    }
}
