//! What must come out of settlements left to themselves, with people who each
//! choose for themselves.

use econ_agents::Script;
use econ_settlements::{Building, Kind, Settings, World};

fn found(people: usize, seed: u64) -> World {
    World::found(people, Settings::default(), seed, 4)
}

fn live(world: &mut World, years: usize) {
    (0..years * 4).for_each(|_| _ = world.live_a_quarter());
}

#[test]
fn a_run_comes_out_the_same_on_any_number_of_cores_and_with_other_luck_differently() {
    let after = |cores, seed| {
        let mut world = World::found(60_000, Settings::default(), seed, cores);
        live(&mut world, 12);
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
fn when_many_die_homes_empty_and_fall_down_and_towns_lose_their_rank() {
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
    let towns = |c: &econ_settlements::Census| c.settlements[Kind::Town as usize];
    assert!(towns(&later) < towns(&calm), "{} towns, {} in calm times", towns(&later), towns(&calm));
}

#[test]
fn an_emptied_place_is_an_empty_site_and_is_settled_again() {
    let mut world = found(20_000, 1);
    world.script = Script::read("year 1 quarter 2, in place 3: danger 100%").unwrap();
    live(&mut world, 1);
    let x = &world.settlements.list[2];
    assert_eq!((x.kind, x.people), (Kind::Empty, 0));
    assert!(x.homes > 0, "its homes still stand");
    live(&mut world, 30);
    let x = &world.settlements.list[2];
    // (its homes can still be moved into)
    assert!(x.people > 0 && x.kind > Kind::Empty, "{x:?}");
}
