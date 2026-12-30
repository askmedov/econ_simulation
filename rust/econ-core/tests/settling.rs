//! New villages on empty land (`settling.rs`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::geography;
use econ_core::rng::RandomStreams;
use econ_core::rules;
use econ_core::settling::{self, Founding, Goal, Party, Settling};
use econ_core::starts;
use econ_core::world::World;
use econ_core::Simulation;

fn region(name: &str, months: i64) -> Config {
    let mut config = Config::from_file(configs_dir().join("regions").join(format!("{name}.json"))).unwrap();
    config.months = months;
    config
}

/// The region of 20 villages where every site is opened as soon as the land
/// is at all crowded, and whoever may go wants to.
fn eager(months: i64) -> Config {
    let mut config = region("region20", months);
    config.settling.opening = 1e6;
    config.settling.stake_months = 0.0;
    config.settling.better = 0.0;
    // (crowded from the start, whatever the seed)
    config.environment.people_per_plot *= 0.8;
    config
}

fn sites(config: &Config) -> Settling {
    Settling::start(config, &geography::build(config).unwrap()).expect("a map with towns")
}

/// `sim`'s world just before the month its villages are founded, and the
/// parties who would set out.
fn about_to_leave(config: &Config) -> (Simulation, Vec<Party>) {
    let mut sim = Simulation::new(config.clone()).unwrap();
    while sim.world.month_of_year() != 10 || sim.world.month < 9 {
        sim.step();
    }
    let parties = settling::parties(&sim.world, config, &RandomStreams::new(7));
    (sim, parties)
}

#[test]
fn a_map_has_the_same_sites_in_every_run_each_well_away_from_the_rest() {
    for name in ["region20", "region100k"] {
        let config = region(name, 0);
        let geo = geography::build(&config).unwrap();
        let there = sites(&config);
        let mut other = config.clone();
        other.seed += 1;
        assert_eq!(there.sites, sites(&other).sites);
        let villages = geo.town.iter().filter(|&&t| !t).count();
        let most = (config.settling.most * villages as f64).round() as usize;
        assert!(!there.sites.is_empty() && there.sites.len() <= most, "{name}: {}", there.sites.len());
        let mut taken: Vec<(f64, f64)> = geo.x.iter().copied().zip(geo.y.iter().copied()).collect();
        for (k, site) in there.sites.iter().enumerate() {
            assert_eq!(site.number, k);
            let nearest = taken.iter().map(|(x, y)| (x - site.x).hypot(y - site.y)).fold(f64::INFINITY, f64::min);
            // (sites are put on the map to ten metres)
            assert!(nearest >= config.settling.gap_km - 0.02, "{name}: {nearest} km from site {k}");
            assert!(site.land > 0.0);
            taken.push((site.x, site.y));
        }
    }
}

#[test]
fn nobody_opens_empty_land_where_there_is_land_to_spare() {
    let cfg = default_config().settling;
    assert_eq!(settling::opening_chance(0.5, &cfg), 0.0);
    assert_eq!(settling::opening_chance(1.0, &cfg), 0.0);
    let chances: Vec<f64> = [1.05, 1.5, 2.0, 4.0].iter().map(|&c| settling::opening_chance(c, &cfg)).collect();
    assert!(chances.windows(2).all(|w| w[0] < w[1]) && chances[0] > 0.0 && chances[3] < 1.0, "{chances:?}");
}

#[test]
fn a_holding_on_fresh_land_feeds_a_family_better_the_more_crowded_and_tired_the_land_at_home() {
    let config = default_config();
    let fresh = |crowded: f64, soil: f64| settling::on_fresh_land(1.0, 1.0, crowded, soil, &config);
    assert!((fresh(1.0, 1.0) - 1.0).abs() < 1e-12, "with as much land as good, they would live as at home");
    assert!(fresh(2.0, 1.0) > fresh(1.0, 1.0) && fresh(1.0, 0.7) > fresh(1.0, 1.0));
}

#[test]
fn a_run_is_the_same_month_for_month_until_its_first_village_is_founded() {
    let config = eager(48);
    let mut without = config.clone();
    without.settling.enabled = false;
    without.new_towns.enabled = false; // (or the sites for towns are still kept)
    let (mut a, mut b) = (Simulation::new(config).unwrap(), Simulation::new(without).unwrap());
    a.run();
    b.run();
    let first = a.records.iter().position(|r| r.new_villages > 0).expect("a village is founded");
    assert!(first >= 9, "they set out in October: month {first}");
    assert_eq!(a.records[..first], b.records[..first]);
    assert_ne!(a.records[first], b.records[first]);
    assert!(b.records.iter().all(|r| r.new_villages == 0 && r.farmland == b.records[0].farmland));
    assert!(b.world.settling.is_none());
}

#[test]
fn two_runs_that_found_different_villages_still_meet_the_same_luck_everywhere_else() {
    let config = eager(0);
    let mut other = config.clone();
    other.settling.opening = 1.0; // (the same sites are opened, but later)
    let (mut a, mut b) = (Simulation::new(config).unwrap(), Simulation::new(other).unwrap());
    let old = a.world.n_locations();
    let mut apart = false;
    let mut events = 0;
    for month in 0..96 {
        a.step();
        b.step();
        apart |= a.world.n_locations() != b.world.n_locations();
        // (what struck each old place, for how long and how hard)
        let struck = |sim: &Simulation| -> Vec<String> {
            let here = sim.world.active_events.iter().filter(|e| e.location < old);
            here.map(|e| format!("{e:?}")).collect()
        };
        assert_eq!(struck(&a), struck(&b), "month {month}");
        events += struck(&a).len() * apart as usize;
    }
    assert!(apart && events > 50, "{events} events since they founded different villages");
}

#[test]
fn only_farming_families_short_of_land_and_free_of_debt_set_out_from_villages_near_by() {
    let config = eager(12);
    let (sim, parties) = about_to_leave(&config);
    let (world, geo) = (&sim.world, &sim.world.geo);
    assert!(!parties.is_empty());
    let mut seen = std::collections::HashSet::new();
    for party in &parties {
        assert_eq!(party.families.len(), config.settling.party as usize);
        let Goal::Site(number) = party.to else { panic!("no village has died out") };
        let site = &world.settling.as_ref().unwrap().sites[number];
        for &h in &party.families {
            let v = world.households.location[h] as usize;
            assert!(seen.insert(h), "a family sets out once");
            assert!(!geo.town[v] && world.households.debt[h] <= 0.0);
            assert!((geo.x[v] - site.x).hypot(geo.y[v] - site.y) <= config.settling.reach_km);
            let size: f64 = (0..world.population.len())
                .filter(|&i| world.population.household[i] as usize == h)
                .map(|i| world.population.count[i] as f64)
                .sum();
            let usual = size / config.environment.people_per_plot * geo.arable[v];
            assert!(world.households.land[h] < config.settling.little * usual);
        }
    }
    // Nobody goes for a life no better than the one they have.
    let mut content = config.clone();
    content.settling.better = 1e9;
    assert_eq!(settling::parties(world, &content, &RandomStreams::new(7)), Vec::new());
}

/// People, coins, grain, animals and tools in all places.
fn everything(world: &World) -> [f64; 5] {
    [
        world.population.count.iter().map(|&c| c as f64).sum(),
        world.money(),
        world.granary().iter().sum(),
        world.households.animals.iter().sum(),
        world.tools.data.iter().sum(),
    ]
}

#[test]
fn founding_a_village_moves_people_and_what_they_own_and_makes_nothing_but_fields() {
    let config = eager(12);
    let (sim, parties) = about_to_leave(&config);
    let mut world = sim.world.clone();
    let mut after = config.clone();
    let (had, land) = (everything(&world), world.land.iter().sum::<f64>());
    let waste: f64 = world.settling.as_ref().unwrap().sites.iter().map(|s| s.land).sum();
    let founding = settling::found(&mut world, &mut after, &parties).unwrap();
    assert_eq!(founding.villages.len(), parties.len());
    for (was, is) in had.iter().zip(everything(&world)) {
        assert!((was - is).abs() <= 1e-9 * was.max(1.0), "{was} became {is}");
    }
    assert_eq!(founding.left.iter().sum::<f64>(), founding.arrived.iter().sum::<f64>());
    // what they plough now was waste before
    let settling = world.settling.as_ref().unwrap();
    let left = settling.sites.iter().map(|s| s.land).sum::<f64>() + settling.waste.iter().sum::<f64>();
    let fields = world.land.iter().sum::<f64>() - land;
    assert!(fields > 0.0 && (waste - left - fields).abs() < 1e-9, "{fields} plots, {} less waste", waste - left);
    assert_eq!(broken_invariants(&world), Vec::<String>::new());
    // and the map they are on is the world's
    assert_eq!(after.villages.len(), world.n_locations());
    let people = rules::people_by_location(&world.population, world.n_locations());
    for f in &founding.villages {
        assert_eq!(people[f.place], f.people);
        assert!(world.geo.market[f.place] >= 0, "it has a market to go to");
    }
}

#[test]
fn a_new_village_clears_its_land_and_lives_on_it_with_the_accounts_in_order() {
    let mut sim = Simulation::new(eager(144)).unwrap();
    let money = sim.world.money();
    for _ in 0..144 {
        sim.step();
        assert_eq!(broken_invariants(&sim.world), Vec::<String>::new(), "month {}", sim.world.month);
        assert!((sim.world.money() - money).abs() <= 1e-9 * money);
    }
    let settling = sim.world.settling.as_ref().unwrap();
    assert!(!settling.settled.is_empty());
    let first = settling.first;
    assert!(settling.waste[first] < 1e-6, "{} plots still waste", settling.waste[first]);
    let last = sim.records.last().unwrap();
    assert!(last.new_villages > 0 && last.new_village_people > 0.0);
    assert!(last.farmland > sim.records[0].farmland);
    assert!(sim.records.windows(2).all(|w| w[1].farmland >= w[0].farmland - 1e-6), "no field is lost");
}

#[test]
fn a_village_that_died_out_is_settled_again_on_its_old_fields() {
    let config = eager(12);
    let (sim, parties) = about_to_leave(&config);
    let mut world = sim.world.clone();
    // Everybody leaves a village no party comes from.
    let gone = (0..world.n_locations())
        .find(|&v| !world.geo.town[v] && parties.iter().all(|p| world.households.location[p.families[0]] as usize != v))
        .unwrap();
    for i in 0..world.population.len() {
        if world.population.location[i] as usize == gone {
            world.population.count[i] = 0;
        }
    }
    world.population.remove_empty();
    let party = Party { to: Goal::Village(gone), ..parties[0].clone() };
    let land = world.land.clone();
    let mut same = config.clone();
    let Founding { villages, .. } = settling::found(&mut world, &mut same, &[party]).unwrap();
    assert!(villages[0].again && villages[0].place == gone);
    assert_eq!(same.villages.len(), config.villages.len(), "the map is as it was");
    assert_eq!(world.land, land, "nobody has to clear what is cleared");
    assert_eq!(broken_invariants(&world), Vec::<String>::new());
    let held = world.households.by_place(world.n_locations(), |h| world.households.land[h])[gone];
    assert!((held + world.lord.land[gone] + world.lenders.land[gone] - land[gone]).abs() < 1e-6);
}

#[test]
fn every_run_lists_its_places_alike_whichever_villages_it_founds() {
    let config = eager(36);
    let places = settling::with_sites(&config).unwrap();
    assert!(places.villages.len() > config.villages.len());
    geography::build(&places).expect("the map with every site is sound");
    let mut sim = Simulation::new(config.clone()).unwrap();
    sim.run();
    for (name, months) in sim.place_series() {
        assert!(months.iter().all(|m| m.len() == places.villages.len()), "{name}");
    }
    let people = rules::people_by_location(&sim.world.population, sim.world.n_locations());
    let listed = sim.laid_out(&people);
    for (v, name) in sim.world.names.iter().enumerate() {
        let at = places.villages.iter().position(|p| p.name == *name).unwrap();
        assert_eq!(listed[at], people[v], "{name}");
    }
    assert_eq!(listed.iter().sum::<f64>(), people.iter().sum::<f64>());
}

#[test]
fn the_chronicle_tells_of_a_new_village_and_where_its_people_came_from() {
    let mut sim = Simulation::new(eager(36)).unwrap();
    sim.run();
    let founded: Vec<_> = sim.chronicle.entries.iter().filter(|e| e.kind == "founded").collect();
    assert!(!founded.is_empty());
    assert!(founded[0].places.iter().all(|d| d.place.starts_with("Newland")
        && d.what.contains("most from")
        && d.what.contains("the lords around laid out")));
    let years: Vec<String> = (1..=3).map(|y| econ_core::chronicle::year_line(&sim.records, y)).collect();
    assert!(years.iter().any(|line| line.contains("new village")), "{years:?}");
}

#[test]
fn empty_land_stays_empty_when_nobody_may_settle_it_and_in_a_village_on_its_own() {
    let mut config = starts::apply(&eager(24), &starts::find("no-new-villages").unwrap()).unwrap();
    config.new_towns.enabled = false;
    assert_eq!(settling::with_sites(&config).unwrap().villages.len(), config.villages.len());
    let mut sim = Simulation::new(config).unwrap();
    sim.run();
    assert!(sim.records.iter().all(|r| r.new_villages == 0));
    assert!(Simulation::new(default_config()).unwrap().world.settling.is_none(), "one village has no map");
}
