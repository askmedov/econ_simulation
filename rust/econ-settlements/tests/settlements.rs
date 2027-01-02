//! What must come out of settlements left to themselves, with people who each
//! choose for themselves.

use econ_agents::Script;
use econ_settlements::{Building, Industry, Kind, Settings, Terrain, World};

fn found(people: usize, seed: u64) -> World {
    World::found(people, Settings::default(), seed, 4)
}

fn live(world: &mut World, years: usize) {
    (0..years * 4).for_each(|_| _ = world.live_a_quarter());
}

#[test]
fn a_run_comes_out_the_same_on_any_number_of_cores_and_with_other_luck_differently() {
    // (enough people for the settlements too to be shared out)
    let after = |cores, seed| {
        let mut world = World::found(350_000, Settings::default(), seed, cores);
        live(&mut world, 6);
        world
    };
    let (one, four, other) = (after(1, 1), after(4, 1), after(4, 2));
    assert!(one.settlements.list == four.settlements.list);
    for (a, b) in one.country.places.iter().zip(&four.country.places) {
        assert!(a.people == b.people && a.homes == b.homes);
    }
    assert!(one.settlements.list != other.settlements.list);
}

#[test]
fn left_alone_for_a_century_the_country_has_settlements_of_every_size() {
    let mut world = found(100_000, 1);
    let before = world.settlements.census();
    live(&mut world, 100);
    let after = world.settlements.census();
    let count = |kind: Kind| after.settlements[kind as usize];
    assert!(count(Kind::Hamlet) >= 10 && count(Kind::Village) >= 100 && count(Kind::Town) >= 4, "{after:?}");
    // One town, whose crafts the others look to, has outgrown them.
    let mut sizes: Vec<u32> = world.settlements.list.iter().map(|x| x.people).collect();
    sizes.sort_unstable();
    let (largest, second) = (sizes[sizes.len() - 1], sizes[sizes.len() - 2]);
    assert!(largest > 2 * before.largest.1 - 500 && largest as f32 > 1.4 * second as f32, "{largest}, {second}");
    // Neither do towns swallow the country, nor does it empty them.
    assert!((0.1..0.3).contains(&after.in_towns()), "{} live in towns", after.in_towns());
    assert!((0.9..1.5).contains(&(after.all_people() as f64 / before.all_people() as f64)));
    let empty = 1.0 - after.lived_in as f64 / after.homes as f64;
    assert!((0.002..0.05).contains(&empty), "{empty} of the homes stand empty");
}

#[test]
fn a_village_grows_with_a_market_place_and_not_without() {
    let mut without = found(100_000, 3);
    let areas = &without.settlements.areas;
    let list = &without.settlements.list;
    // The village farthest from any market.
    let villages = (0..list.len()).filter(|&number| list[number].kind == Kind::Village && list[number].people > 500);
    let village = villages.max_by(|&a, &b| areas.far[a].total_cmp(&areas.far[b])).unwrap();
    let keeps = Settings { market_opens: f32::INFINITY, market_keeps: 1000.0, ..Settings::default() };
    let mut with = World::found(100_000, keeps.clone(), 3, 4);
    without.settlements.settings = keeps;
    with.settlements.list[village].stands[Building::MarketPlace as usize] = 1.0;
    with.settlements.list[village].market_wanted = true;
    let start = without.settlements.list[village].people;
    live(&mut without, 40);
    live(&mut with, 40);
    let (a, b) = (&without.settlements.list[village], &with.settlements.list[village]);
    assert!(!a.has_market() && b.has_market());
    assert!(b.market_people > 2000.0, "{} people come", b.market_people);
    assert!(b.people as f32 > 1.2 * a.people as f32, "{start} people: {} without and {} with", a.people, b.people);
}

#[test]
fn when_many_die_homes_empty_and_fall_down_and_places_lose_their_rank() {
    let run = |script: &str| {
        let mut world = found(100_000, 1);
        world.script = Script::read(script).unwrap();
        live(&mut world, 5);
        let before = world.settlements.census();
        live(&mut world, 5);
        let soon = world.settlements.census();
        live(&mut world, 30);
        (before, soon, world.settlements.census())
    };
    let (_, _, calm) = run("");
    let (before, soon, later) =
        run("year 6 quarters 1-2, in towns: danger 15%\nyear 6 quarter 3 to year 7 quarter 1: danger 15%");
    // (towns are struck twice, as in 1348: they keep about half their people)
    assert!((0.5..0.75).contains(&(soon.all_people() as f64 / before.all_people() as f64)));
    let empty = |c: &econ_settlements::Census| 1.0 - c.lived_in as f64 / c.homes as f64;
    assert!(empty(&soon) > 0.1, "{} stand empty soon after", empty(&soon));
    assert!(empty(&later) < 0.04, "{} still do long after", empty(&later));
    assert!(later.fallen > calm.fallen + 5000, "{} homes fell, {} in calm times", later.fallen, calm.fallen);
    // Towns, struck harder, are smaller for long. Some villages are only hamlets now.
    let (now, else_) = (later.in_towns(), calm.in_towns());
    assert!(now < 0.92 * else_, "{now} live in towns, {else_} in calm times");
    let villages = |c: &econ_settlements::Census| c.settlements[Kind::Village as usize..].iter().sum::<u32>();
    let (now, else_) = (villages(&later), villages(&calm));
    assert!(now + 5 < else_, "{now} villages and towns, {else_} in calm times");
}

#[test]
fn an_emptied_place_is_an_empty_site_and_is_settled_again() {
    let mut world = found(20_000, 1);
    world.script = Script::read("year 1 quarter 2, in place 3: danger 100%").unwrap();
    (0..2).for_each(|_| _ = world.live_a_quarter());
    let x = &world.settlements.list[2];
    assert_eq!((x.kind, x.people), (Kind::Empty, 0));
    assert!(x.homes > 0, "its homes still stand");
    live(&mut world, 30);
    let x = &world.settlements.list[2];
    // (its homes can still be moved into)
    assert!(x.people > 0 && x.kind > Kind::Empty, "{x:?}");
}

#[test]
fn mines_feed_the_people_beside_them_who_go_back_to_the_land_when_nobody_wants_what_is_dug() {
    const DUG: [Industry; 3] = [Industry::Iron, Industry::Lead, Industry::Coal];
    let (mut working, mut closed) = (found(200_000, 1), found(200_000, 1));
    DUG.iter().for_each(|&industry| closed.settlements.wanted[industry as usize] = 0.0);
    live(&mut working, 1);
    live(&mut closed, 1);
    let list = working.settlements.list.iter().enumerate();
    let mines: Vec<usize> =
        list.filter(|(_, x)| x.known_for.is_some_and(|i| DUG.contains(&i))).map(|(at, _)| at).collect();
    assert!(mines.len() >= 5, "{} places are known for what they dig", mines.len());
    for &place in &mines {
        let x = &working.settlements.list[place];
        assert_eq!(x.site.terrain, Terrain::Hills);
        assert!(x.site.deposits.iter().any(|d| x.known_for == Some(d.industry) && d.dug > 0.0));
    }
    live(&mut working, 39);
    live(&mut closed, 39);
    let sum = |world: &World, of: fn(&World, usize) -> u32| mines.iter().map(|&at| of(world, at)).sum::<u32>() as f32;
    let people = |world: &World, at: usize| world.settlements.list[at].people;
    let craftsmen = |world: &World, at: usize| world.country.places[at].workers[2];
    let (with, without) = (sum(&working, people), sum(&closed, people));
    assert!(with > 1.1 * without, "{with} people by working mines, {without} by closed ones");
    let (with, without) = (sum(&working, craftsmen), sum(&closed, craftsmen));
    assert!(with > 3.0 * without, "{with} craftsmen by working mines, {without} by closed ones");
}

#[test]
fn villages_that_raise_no_levy_fall_behind_their_neighbours() {
    let mut world = found(200_000, 1);
    // (every other village, so that both have the same country and luck)
    let villages: Vec<usize> =
        (0..world.settlements.list.len()).filter(|&at| world.settlements.list[at].kind == Kind::Village).collect();
    let (without, with): (Vec<usize>, Vec<usize>) = villages.iter().partition(|&&place| place % 2 == 0);
    for &place in &without {
        world.settlements.list[place].purse.held = Some(0.0);
    }
    let people =
        |world: &World, of: &[usize]| of.iter().map(|&place| world.settlements.list[place].people as f64).sum::<f64>();
    let before = (people(&world, &without), people(&world, &with));
    live(&mut world, 40);
    let grown = (people(&world, &without) / before.0, people(&world, &with) / before.1);
    assert!(grown.1 > 1.1 * grown.0, "{} times the people without a levy, {} with", grown.0, grown.1);
    let wells = |of: &[usize]| {
        let list = of.iter().map(|&place| &world.settlements.list[place]);
        list.map(|x| x.share(Building::Well, &world.settlements.settings)).sum::<f32>() / of.len() as f32
    };
    assert!(wells(&with) > 0.9 && wells(&without) < 0.5, "wells for {} and {}", wells(&with), wells(&without));
    assert!(without.iter().all(|&place| world.settlements.list[place].purse.levy == 0.0));
}
