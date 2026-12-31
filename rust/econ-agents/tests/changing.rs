//! Changed conditions, and the same country with and without them.

use econ_agents::compare::{compare, Comparison, Fared, Pair};
use econ_agents::founding::Founding;
use econ_agents::year::{self, YEAR};
use econ_agents::{Conditions, Country, Person, Script, Settings, StandIn};

fn found(people: usize, seed: u64) -> Country {
    Country::found(people, &Founding::default(), Settings::default(), &Conditions::default(), seed, 4)
}

fn read(script: &str) -> Script {
    Script::read(script).unwrap()
}

/// Three times with and without.
fn compared(people: usize, script: &str, years: usize) -> Comparison {
    compare((1..4).map(|seed| found(people, seed)), &StandIn::default(), &read(script), years, 5)
}

fn live(country: &mut Country, script: &Script, quarters: usize) {
    for _ in 0..quarters {
        let conditions = script.for_all(&StandIn::default(), country);
        country.live_a_quarter(&conditions);
    }
}

fn people(country: &Country) -> impl Iterator<Item = &Person> {
    country.places.iter().flat_map(|p| &p.people)
}

fn group<'a>(compared: &'a Comparison, name: &str) -> &'a Fared {
    compared.fared.iter().find(|group| group.name == name).unwrap()
}

/// How many times as many with the change as without.
fn times([without, with]: Pair<f64>) -> f64 {
    with / without
}

#[test]
fn nothing_differs_until_the_script_begins_and_then_it_does() {
    let script = read("year 3 quarter 2: food x3");
    let (mut without, mut with) = (found(20_000, 1), found(20_000, 1));
    for quarter in 0..12 {
        live(&mut without, &Script::default(), 1);
        live(&mut with, &script, 1);
        assert_eq!(people(&without).eq(people(&with)), quarter < 9, "quarter {quarter}");
    }
}

#[test]
fn a_pair_that_shares_its_first_years_is_the_same_as_two_whole_runs() {
    let script = "year 3 quarter 2, in 40% of places: food x3, pay x0.8\nfrom year 4: illness x2";
    let pair = compare(std::iter::once(found(20_000, 1)), &StandIn::default(), &read(script), 5, 5);
    assert_eq!(pair.from, 2);
    for (k, script) in [Script::default(), read(script)].iter().enumerate() {
        let mut whole = found(20_000, 1);
        (whole.cores, whole.eight) = (1, false);
        for (year, row) in pair.runs[0].iter().enumerate() {
            live(&mut whole, script, YEAR);
            assert_eq!(row[k].0[year::PEOPLE], whole.people() as f64, "year {year}");
            assert_eq!(row[k].0[year::HELD], whole.coins() as f64 / whole.people() as f64);
        }
    }
}

#[test]
fn a_change_that_changes_nothing_makes_no_difference() {
    let same = compared(10_000, "from year 2: food x1, pay x1, danger 0%", 5);
    for column in 0..year::COLUMNS.len() {
        assert_eq!(same.gap(column, 0, 5).gap, 0.0);
    }
    for group in &same.fared {
        assert!(group.died[0] == group.died[1] && group.satisfied[0] == group.satisfied[1]);
    }
}

#[test]
fn a_change_reaches_the_places_and_the_time_it_names() {
    let mut country = found(100_000, 1);
    let script = read(
        "year 1 quarter 2, in towns: food x2\nyear 1 quarter 2, within 1 of place 60: pay in crafts x0.5, danger 10%",
    );
    for quarter in 0..3 {
        let usual = StandIn::default().for_all(&country);
        let changed = script.for_all(&StandIn::default(), &country);
        let dearer = (0..usual.len()).filter(|&i| changed[i].food_price == usual[i].food_price * 2).count();
        let poorer: Vec<usize> = (0..usual.len()).filter(|&i| changed[i].pay[2] == usual[i].pay[2] * 0.5).collect();
        if quarter == 1 {
            assert_eq!(dearer, country.places.iter().filter(|p| p.town).count());
            assert!(poorer.len() == 5 && poorer.contains(&59), "{poorer:?}");
            assert!(poorer.iter().all(|&i| changed[i].danger == 0.1 && changed[i].pay[0] == usual[i].pay[0]));
        } else {
            assert_eq!(usual, changed);
        }
        country.live_a_quarter(&changed);
    }
}

#[test]
fn a_famine_kills_the_poorest_most_and_the_country_slowly_makes_up_for_it() {
    let famine = compared(50_000, "years 5-6: food x3\nyear 7: food x1.5", 25);
    let gap = |column: usize, from: usize, to: usize| famine.gap(column, from, to).gap;
    let [poorest, richest] =
        ["poorest fifth", "richest fifth"].map(|name| times(group(&famine, name).share(group(&famine, name).died)));
    println!(
        "people {:.1}% after the famine, {:.1}% twelve years on; {poorest:.2} times as many of the poorest died, {richest:.2} of the richest",
        gap(year::PEOPLE, 6, 7),
        gap(year::PEOPLE, 18, 19)
    );
    assert!(poorest > 2.0 && richest < 1.15);
    assert!((-18.0..-6.0).contains(&gap(year::PEOPLE, 6, 7)));
    assert!(gap(year::PEOPLE, 18, 19) > gap(year::PEOPLE, 6, 7) + 1.0);
    // Fewer marry and more move in the bad years, and more marry after.
    assert!(gap(year::WEDDINGS, 4, 6) < -4.0 && gap(year::MOVED, 4, 6) > 0.3 && gap(year::WEDDINGS, 7, 8) > 4.0);
    // It dies down, and doesn't swing back and forth.
    let satisfied: Vec<f64> = (7..25).map(|year| gap(year::SATISFACTION, year, year + 1)).collect();
    println!("satisfaction from the year after on {satisfied:.3?}");
    assert!(satisfied.windows(2).all(|two| two[1] < two[0] + 0.002));
    assert!(satisfied[6..].iter().all(|gap| gap.abs() < 0.004));
}

#[test]
fn in_a_plague_the_widowed_soon_marry_again_but_the_country_stays_smaller_for_long() {
    let script = "year 5 quarters 3-4, in towns: danger 15%\nyear 6 quarters 1-3: danger 15%\nfrom year 7: pay x1.3";
    let plague = compared(50_000, script, 20);
    let gap = |column: usize, from: usize, to: usize| plague.gap(column, from, to).gap;
    println!(
        "people {:.1}%, and {:.1}% thirteen years on; weddings {:+.1} in the plague year; births {:+.1}, coins {:+.1}% after",
        gap(year::PEOPLE, 5, 6),
        gap(year::PEOPLE, 19, 20),
        gap(year::WEDDINGS, 5, 6),
        gap(year::BIRTHS, 6, 16),
        gap(year::HELD, 6, 16)
    );
    assert!((-48.0..-35.0).contains(&gap(year::PEOPLE, 5, 6)) && gap(year::PEOPLE, 19, 20) < -33.0);
    assert!(gap(year::WEDDINGS, 5, 6) > 30.0);
    // Better paid, they have more children.
    assert!(gap(year::BIRTHS, 6, 16) > 1.0 && gap(year::HELD, 6, 16) > 10.0);
    // It doesn't ask who is rich.
    let died = ["poorest fifth", "richest fifth"].map(|name| group(&plague, name).share(group(&plague, name).died));
    assert!((died[0][1] - died[1][1]).abs() < 5.0);
}

#[test]
fn when_crafts_pay_half_craftsmen_leave_over_years_and_only_they_mind_it() {
    let crafts = compared(50_000, "from year 5: pay in crafts x0.5", 12);
    let new_trade: Vec<f64> = (4..12).map(|year| crafts.gap(year::NEW_TRADE, year, year + 1).gap).collect();
    println!("new trade % a quarter, year by year {new_trade:.2?}");
    // Not all at once: most in the second year, then ever fewer.
    assert!(new_trade[1] > new_trade[0] && new_trade[2] < new_trade[1] && new_trade[7] < new_trade[2] / 2.0);
    let (craftsmen, farmers) = (group(&crafts, "crafts"), group(&crafts, "farming"));
    let changed = craftsmen.share(craftsmen.changed_trade);
    println!("changed trade within five years: {changed:.1?}, satisfied {:.3?}", craftsmen.satisfaction());
    assert!(changed[0] < 1.0 && (10.0..50.0).contains(&changed[1]));
    assert!(craftsmen.satisfaction()[1] < craftsmen.satisfaction()[0] - 0.01);
    assert!(farmers.satisfaction()[1] > farmers.satisfaction()[0] - 0.002);
}

#[test]
fn a_bad_year_in_one_part_of_the_country_sends_people_to_the_others() {
    // (the same places as the script's)
    let script = read("year 5, within 2 of place 60: food x4, pay in farming x0.5");
    let (mut without, mut with) = (found(100_000, 1), found(100_000, 1));
    live(&mut without, &script, 16);
    live(&mut with, &script, 16);
    let hit: Vec<bool> = {
        let usual = StandIn::default().for_all(&with);
        let changed = script.for_all(&StandIn::default(), &with);
        usual.iter().zip(&changed).map(|(a, b)| a != b).collect()
    };
    live(&mut without, &Script::default(), 8);
    live(&mut with, &script, 8);
    let living = |country: &Country, in_hit: bool| {
        let places = country.places.iter().zip(&hit).filter(|(_, &hit)| hit == in_hit);
        places.map(|(p, _)| p.people.len()).sum::<usize>() as f64
    };
    let [there, elsewhere] = [true, false].map(|hit| living(&with, hit) / living(&without, hit));
    println!("{} places hit: people there x{there:.3}, elsewhere x{elsewhere:.3}", hit.iter().filter(|&&h| h).count());
    assert!(there < 0.85 && elsewhere > 1.003);
}

#[test]
fn whatever_a_script_does_people_and_coins_add_up() {
    // (`live_a_quarter` checks it each quarter)
    for script in [
        "from year 1: food x0, firewood x0, goods x0",
        "from year 1: pay x0, food x100",
        "from year 1: pay x100, homes x100, openings x100, healer room x100, seats x100, healer fee x100",
        "from year 1: illness x100, healer fee x0, school fee x0, apprentice fee x0, homes x0",
        "year 2: danger 100%",
    ] {
        let mut country = found(10_000, 1);
        live(&mut country, &read(script), 12);
        assert_eq!(country.people() == 0, script.contains("100%"), "{script}");
    }
}

#[test]
fn the_ready_made_scripts_can_be_read() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts");
    let scripts = std::fs::read_dir(folder).unwrap().map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
    let country = found(100_000, 1);
    let mut read_all = 0;
    for text in scripts {
        let script = Script::read(&text).unwrap();
        script.check(&country).unwrap();
        read_all += 1;
    }
    assert_eq!(read_all, 4);
}
