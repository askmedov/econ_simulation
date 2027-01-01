//! What must come out of who owns what a place offers, and who pays for it.

use econ_agents::Script;
use econ_settlements::payments::For;
use econ_settlements::services::{Held, CHARGED};
use econ_settlements::{Building, Kind, Settings, Settlement, World};

fn found(people: usize, seed: u64, change: impl Fn(&mut Settings)) -> World {
    let mut settings = Settings::default();
    change(&mut settings);
    World::found(people, settings, seed, 2)
}

fn live(world: &mut World, years: usize) {
    (0..years * 4).for_each(|_| _ = world.live_a_quarter());
}

fn held(held: Option<Held>, seed: u64) -> World {
    let mut world = found(50_000, seed, |s| s.services.held = held);
    live(&mut world, 40);
    world
}

/// The share who read of those who have grown up under it, from 14 to 30.
fn read(world: &World) -> f32 {
    let of_age = || {
        let people = world.country.places.iter().flat_map(|place| &place.people);
        people.filter(|p| (14..30).contains(&p.years(world.country.quarter)))
    };
    of_age().filter(|p| p.reads).count() as f32 / of_age().count() as f32
}

fn all(world: &World, of: impl Fn(&Settlement) -> f32) -> f32 {
    world.settlements.list.iter().map(of).sum()
}

#[test]
fn held_private_the_levy_is_low_and_few_read_and_held_public_the_other_way_round() {
    let [public, private, free] = [Some(Held::Public), Some(Held::Private), None].map(|how| held(how, 1));
    let levy = |world: &World| world.settlements.census().levied;
    assert!(levy(&public) > 1.5 * levy(&free) && levy(&free) > 1.5 * levy(&private));
    let [all_public, all_private, as_they_like] = [read(&public), read(&private), read(&free)];
    assert!(all_public > 1.5 * all_private, "{all_public} read, and {all_private}");
    assert!(as_they_like > 1.5 * all_private, "{as_they_like} read, and {all_private}");
    // Schools pay only where there are many people.
    let schools = |world: &World| all(world, |x| x.stands[Building::School as usize]);
    assert!(schools(&private) < 0.3 * schools(&public));
    let owned = |world: &World, what: Building| {
        all(world, |x| x.services.private[what as usize]) / all(world, |x| x.stands[what as usize])
    };
    assert!(CHARGED.iter().all(|&what| owned(&public, what) == 0.0));
    assert!(owned(&private, Building::Mill) > 0.9);
    // Left to decide, some places do it one way and some the other.
    let villages = || free.settlements.list.iter().filter(|x| x.kind >= Kind::Village && x.council.sits());
    let pays = |at_least: f32| villages().filter(|x| x.services.paid[0] >= at_least).count() as f32;
    let n = villages().count() as f32;
    assert!(pays(0.5) > 0.1 * n && pays(0.1) < 0.9 * n, "{} pay for most of healing, of {n}", pays(0.5));
    assert!((0.5..0.98).contains(&owned(&free, Building::Mill)));
}

#[test]
fn owners_live_where_what_they_own_stands_and_get_what_others_pay_to_use_it() {
    let mut world = found(50_000, 2, |_| ());
    let mut earned = 0;
    for _ in 0..30 * 4 {
        world.live_a_quarter();
        for (x, place) in world.settlements.list.iter().zip(&world.country.places) {
            for what in CHARGED {
                let parts: f32 = x.services.owned.iter().filter(|owned| owned.what == what).map(|x| x.part).sum();
                let private = x.services.private[what as usize];
                assert!((parts - private).abs() < 0.01 && private <= x.stands[what as usize] + 0.01);
            }
            for (payment, what_for) in &x.dues.list {
                match what_for {
                    For::Earnings => {
                        assert!(payment.coins > 0 && payment.lasting);
                        assert!(x.services.owned.iter().any(|owned| owned.person == payment.person));
                    }
                    For::Builds { .. } | For::Buys { .. } => {
                        assert!(payment.coins < 0 && place.people.iter().any(|p| p.id == payment.person));
                    }
                    _ => (),
                }
            }
            earned += x.flows.earned;
        }
    }
    assert!(earned > 0);
    // (That coins add up is seen to every quarter, `World::live_a_quarter`.)
    let sides = |of: fn(&econ_settlements::payments::Flows) -> i64| all(&world, |x| (of(&x.flows) > 0) as u32 as f32);
    assert!(sides(|x| x.earned) > 50.0 && sides(|x| x.built) > 10.0);
}

#[test]
fn granaries_take_some_of_the_price_off_in_a_famine_and_cost_much_in_all_other_years() {
    let lived = |with: bool, seed: u64| {
        let store = |s: &mut Settings| {
            s.services.store_most = if with { 1.0 } else { 0.0 };
            s.services.told = if with { 0.5 } else { 0.0 };
        };
        let mut world = found(40_000, seed, store);
        world.script = Script::read("years 26-26: food x2").expect("it reads");
        live(&mut world, 25);
        let levy = world.settlements.census().levied;
        live(&mut world, 1);
        let answers = &world.country.answers;
        let spent = answers.iter().map(|x| x.food_spent).sum::<i64>() as f64;
        (levy, spent * 1000.0 / answers.iter().map(|x| x.food_bought).sum::<u64>() as f64)
    };
    for seed in [1, 2] {
        let ((levy, price), (levy_without, price_without)) = (lived(true, seed), lived(false, seed));
        // (The last quarter's. By then most of it is gone.)
        assert!(price < price_without - 3.0, "food at {price} against {price_without}");
        assert!(levy > levy_without + 0.005, "a levy of {levy} against {levy_without}");
    }
}

#[test]
fn places_lay_in_food_once_they_have_known_a_famine() {
    let mut world = found(40_000, 1, |_| ());
    world.script = Script::read("years 20-21: food x2.5").expect("it reads");
    let have = |world: &World| all(world, |x| (x.services.store >= 1.0) as u32 as f32);
    live(&mut world, 19);
    let before = have(&world);
    live(&mut world, 8);
    assert!(have(&world) > before + 20.0, "{} places, and {before} before", have(&world));
}
