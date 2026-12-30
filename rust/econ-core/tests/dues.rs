//! Rents and tolls: what the lords who found villages and market towns lay
//! out, and what they take (`dues.rs`).

use econ_core::checks::broken_invariants;
use econ_core::config::{configs_dir, default_config, Config};
use econ_core::dues::{raise, Venture};
use econ_core::geography::{self, Geography};
use econ_core::grid::Grid;
use econ_core::new_towns;
use econ_core::rng::RandomStreams;
use econ_core::rules;
use econ_core::settling::{self, Goal, Party};
use econ_core::starts;
use econ_core::towns;
use econ_core::Simulation;

/// The region of 100 villages where whoever may found a village or a town
/// is quick to, for as long as the lords can pay.
fn eager(months: i64) -> Config {
    let mut config = Config::from_file(configs_dir().join("regions/region100.json")).unwrap();
    config.months = months;
    for opening in [&mut config.settling.opening, &mut config.new_towns.opening] {
        *opening = 1e6;
    }
    for months in [&mut config.settling.stake_months, &mut config.new_towns.stake_months] {
        *months = 0.0;
    }
    config.new_towns.serves = 0.33;
    config.settling.better = 0.0;
    config.environment.people_per_plot *= 0.8; // (crowded from the start)
    config.dues.outlay_months = 1.0;
    config
}

/// The world just before the month places are founded, and who would go.
fn about_to_leave(config: &Config) -> (Simulation, Vec<Party>) {
    let mut sim = Simulation::new(config.clone()).unwrap();
    while sim.world.month_of_year() != 10 || sim.world.month < 9 {
        sim.step();
    }
    let streams = RandomStreams::new(7);
    let mut parties = settling::parties(&sim.world, &sim.config, &streams);
    parties.extend(new_towns::parties(&sim.world, &sim.config, &streams, &parties));
    (sim, parties)
}

fn sum(of: &[f64]) -> f64 {
    of.iter().sum()
}

#[test]
fn the_lords_around_raise_what_a_place_costs_each_in_step_with_his_purse() {
    let near = [true, true, false, true];
    let mut purses = [30.0, 10.0, 1000.0, 0.0];
    assert_eq!(raise(&mut purses, &near, 20.0), Some(vec![(0, 15.0), (1, 5.0)]));
    assert_eq!(purses, [15.0, 5.0, 1000.0, 0.0]);
    // (whoever lives farther off pays nothing, however rich)
    assert_eq!(raise(&mut purses, &near, 20.1), None);
    assert_eq!(purses, [15.0, 5.0, 1000.0, 0.0]);
}

#[test]
fn a_place_is_worth_as_many_years_of_its_dues_as_land_sells_for_less_the_years_without_rent() {
    let mut config = default_config();
    config.credit.years_purchase = 15.0;
    config.dues.free_years = 5.0;
    config.dues.outlay_months = 6.0;
    let venture = |rents: f64, tolls: f64| Venture { families: 10.0, wage: 2.0, rents, tolls };
    assert_eq!(venture(0.0, 0.0).outlay(&config), 120.0);
    assert!(venture(12.0, 0.0).pays(&config) && !venture(11.9, 0.0).pays(&config));
    assert!(venture(0.0, 8.0).pays(&config) && !venture(0.0, 7.9).pays(&config));
}

#[test]
fn nobody_founds_a_place_the_lords_cannot_pay_for_or_would_not() {
    let config = eager(0);
    let (mut sim, parties) = about_to_leave(&config);
    let is_town = |party: &Party| matches!(party.to, Goal::Town(_));
    assert!(parties.iter().any(is_town) && !parties.iter().all(is_town));
    // Between them they lay out no more than they have.
    let mut left = sim.world.lord.purse.clone();
    parties.iter().flat_map(|party| &party.paid).for_each(|&(v, coins)| left[v] -= coins);
    assert!(left.iter().all(|&coins| coins >= -1e-9));
    let founded = |sim: &Simulation, config: &Config| {
        let streams = RandomStreams::new(7);
        settling::parties(&sim.world, config, &streams).len()
            + new_towns::parties(&sim.world, config, &streams, &[]).len()
    };
    let mut dear = (*sim.config).clone();
    dear.dues.outlay_months = 1e4;
    assert_eq!(founded(&sim, &dear), 0);
    let mut worthless = (*sim.config).clone();
    (worthless.dues.land_rent, worthless.dues.burgage_rent, worthless.dues.toll) = (0.0, 0.0, 0.0);
    assert_eq!(founded(&sim, &worthless), 0);
    sim.world.lord.purse.fill(0.0);
    let config = (*sim.config).clone();
    assert_eq!(founded(&sim, &config), 0);
}

#[test]
fn what_the_lords_lay_out_pays_the_settlers_and_no_coin_is_made() {
    let (mut sim, parties) = about_to_leave(&eager(0));
    let mut config = (*sim.config).clone();
    let (money, purses) = (sim.world.money(), sim.world.lord.purse.clone());
    let had: Vec<f64> =
        parties.iter().map(|p| p.families.iter().map(|&h| sim.world.households.money[h]).sum()).collect();
    let founding = settling::found(&mut sim.world, &mut config, &parties).unwrap();
    let world = &sim.world;
    assert!((world.money() - money).abs() <= 1e-9 * money);
    let laid_out: f64 = founding.villages.iter().map(|f| f.outlay).sum();
    assert!(laid_out > 0.0 && (world.dues.flows.laid_out - laid_out).abs() < 1e-6);
    assert!((sum(&purses) - sum(&world.lord.purse) - laid_out).abs() < 1e-6);
    let held = world.households.by_place(world.n_locations(), |h| world.households.money[h]);
    for (f, had) in founding.villages.iter().zip(had).filter(|(f, _)| f.trade.is_none()) {
        assert!((held[f.place] - had - f.outlay).abs() < 1e-6, "{}", world.names[f.place]);
        assert_eq!(world.dues.founded[f.place], Some(world.month));
    }
    // (a town's richest founders put coins into lending, but none of these)
    for f in founding.villages.iter().filter(|f| f.trade.is_some()) {
        assert!(held[f.place] > f.outlay);
    }
}

#[test]
fn a_new_village_pays_its_founder_rent_once_its_first_years_are_past() {
    let mut config = eager(60);
    config.dues.free_years = 2.0;
    let mut sim = Simulation::new(config).unwrap();
    let money = sim.world.money();
    let mut first: Option<i64> = None;
    for _ in 0..60 {
        let month = sim.world.month;
        let record = sim.step();
        let broken = broken_invariants(&sim.world);
        assert!(broken.is_empty(), "month {month}: {broken:?}");
        assert!((sim.world.money() - money).abs() <= 1e-9 * money);
        if record.laid_out > 0.0 {
            first.get_or_insert(month);
        }
        if record.new_rents > 0.0 || record.new_rent_grain > 0.0 {
            assert_eq!(record.month, sim.config.dues.rent_month);
            assert!(month - first.expect("a place was founded") >= 24);
        }
    }
    let total = |of: fn(&econ_core::metrics::MonthRecord) -> f64| sim.records.iter().map(of).sum::<f64>();
    assert!(total(|r| r.laid_out) > 0.0 && total(|r| r.new_rents) > 0.0 && total(|r| r.tolls) > 0.0);
    // Where it is due it counts in how light a village's burdens are, and the
    // old villages, whose lords take their share of the harvest, pay none.
    let world = &sim.world;
    let share = world.dues.rent_share(world.month, &world.geo, &sim.config.dues);
    for v in 0..world.n_locations() {
        let due = !world.geo.town[v] && world.dues.founded[v].is_some_and(|since| world.month - since >= 24);
        assert_eq!(share[v], if due { sim.config.dues.land_rent } else { 0.0 }, "{}", world.names[v]);
    }
    assert!(share.iter().any(|&s| s > 0.0) && share[..102].iter().all(|&s| s == 0.0));
}

#[test]
fn a_run_is_the_same_to_the_last_bit_until_the_first_place_is_founded() {
    let mut on = Config::from_file(configs_dir().join("regions/region20.json")).unwrap();
    on.months = 36;
    on.settling.opening = 0.0;
    let mut off = on.clone();
    off.dues.enabled = false;
    let (mut with, mut without) = (Simulation::new(on).unwrap(), Simulation::new(off).unwrap());
    for _ in 0..36 {
        assert_eq!(with.step(), without.step());
        let (a, b) = (&with.world, &without.world);
        assert_eq!((&a.households.grain, &a.households.money), (&b.households.grain, &b.households.money));
        assert_eq!((&a.lord.purse, &a.lord.barn), (&b.lord.purse, &b.lord.barn));
    }
}

#[test]
fn rent_is_paid_in_coins_then_in_grain_and_let_go_in_a_famine() {
    let (mut sim, parties) = about_to_leave(&eager(0));
    let mut config = (*sim.config).clone();
    let founding = settling::found(&mut sim.world, &mut config, &parties).unwrap();
    config.dues.free_years = 0.0;
    let village = founding.villages.iter().find(|f| f.trade.is_none()).expect("a village").place;
    let n = sim.world.n_locations();
    let (price, wage) = (sim.world.food_price(), sim.world.wage_level.clone());
    let world = &mut sim.world;
    world.dues.plot_rent = vec![6.0; n];
    let hh_len = world.households.len();
    let size = econ_core::households::sizes(&world.population, hh_len);
    let mut theirs = (0..hh_len).filter(|&h| world.households.location[h] as usize == village && size[h] > 0.0);
    let (rich, poor, broke) = (theirs.next().unwrap(), theirs.next().unwrap(), theirs.next().unwrap());
    let hh = &mut world.households;
    for h in [rich, poor, broke] {
        hh.land[h] = 2.0;
    }
    (hh.money[rich], hh.money[poor], hh.money[broke]) = (100.0, 1.0, 0.0);
    (hh.grain[rich], hh.grain[poor], hh.grain[broke]) = (50.0, 50.0, 0.0);
    let due = config.dues.land_rent * 6.0 * 2.0;
    let living: Vec<bool> = size.iter().map(|&s| s > 0.0).collect();
    let month = world.month;
    let collect = |world: &mut econ_core::world::World, famine: bool| {
        let geo = world.geo.clone();
        econ_core::dues::collect_rents(
            &mut world.dues,
            &mut world.households,
            &mut world.lord,
            month,
            &geo,
            &wage,
            &price,
            &vec![famine; n],
            &living,
            &vec![0.0; hh_len],
            &config,
        )
    };
    let (purse, barn) = (world.lord.purse[village], world.lord.barn[village]);
    assert_eq!(sum(&collect(world, true)), 0.0);
    assert_eq!((world.households.money[rich], world.lord.purse[village]), (100.0, purse));
    let grain = collect(world, false);
    let hh = &world.households;
    assert!((hh.money[rich] - (100.0 - due)).abs() < 1e-9 && hh.grain[rich] == 50.0);
    assert!(hh.money[poor] == 0.0 && (hh.grain[poor] - (50.0 - (due - 1.0) / price[village])).abs() < 1e-9);
    assert_eq!((hh.money[broke], hh.grain[broke]), (0.0, 0.0));
    assert!(world.lord.purse[village] >= purse + due);
    assert!((world.lord.barn[village] - barn - grain[village]).abs() < 1e-9 && grain[village] > 0.0);
}

/// The region with every site for a village and a town lived in.
fn all_founded(toll: f64) -> (Config, Geography) {
    let mut config = eager(0);
    config.dues.toll = toll;
    let config = settling::with_sites(&config).unwrap();
    let geo = geography::build(&config).unwrap();
    (config, geo)
}

#[test]
fn a_toll_is_asked_at_the_gate_of_a_new_town_and_nowhere_else() {
    let (config, geo) = all_founded(0.02);
    let new_town = |t: usize| geo.town[t] && config.villages[t].population == 0;
    let mut asked = 0;
    for v in 0..geo.x.len() {
        let due = !geo.town[v] && new_town(geo.market[v] as usize);
        assert_eq!(geo.toll[v], if due { 0.02 } else { 0.0 }, "{}", config.villages[v].name);
        asked += due as usize;
    }
    assert!(asked > 0 && asked < geo.x.len());
}

#[test]
fn a_toll_comes_out_of_what_the_seller_gets_and_goods_are_carted_only_where_they_fetch_it_too() {
    let loads = |toll: f64, gap: f64| {
        let (config, geo) = all_founded(toll);
        let (n, k) = (geo.x.len(), config.products.len());
        let village = (0..n).find(|&v| geo.toll[v] > 0.0 || toll == 0.0 && !geo.town[v]).unwrap();
        let v = (0..n).find(|&v| !geo.town[v] && config.villages[geo.market[v] as usize].population == 0);
        let v = v.unwrap_or(village);
        let town = geo.market[v] as usize;
        let cloth = config.product_for("comfort");
        let mut prices = Grid::new(n, k, 1.0);
        prices.set(town, cloth, (1.0 + gap) / (1.0 - geo.transport[v] * config.products[cloth].carriage));
        let (wanted, stock) = (Grid::new(n, k, 10.0), Grid::new(n, k, 100.0));
        let food = config.product_for("food");
        let cart = towns::carts(&prices, &geo, &wanted, &stock, &vec![1e6; n], &vec![1.0; n], food, &config);
        let leg = (0..cart.src.len()).find(|&q| cart.src[q] == v && cart.dst[q] == town).unwrap();
        (cart.goods.get(leg, cloth), cart, v, town, cloth)
    };
    // Worth a hundredth more than the way costs: carted, but not for a toll
    // of two.
    assert!(loads(0.0, 0.01).0 > 0.0);
    assert_eq!(loads(0.02, 0.01).0, 0.0);
    let (carted, cart, maker, town, cloth) = loads(0.02, 0.1);
    assert!(carted > 0.0);
    // All of it sells: the maker is paid but for the toll, which is the town's.
    let n = cart.grain_in.len();
    let coming = cart.incoming(n).column(cloth);
    let (mut stock, mut cash, mut asked, mut tolls) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let spent: Vec<f64> = coming.iter().map(|goods| 3.0 * goods).collect();
    towns::settle(&cart, cloth, &mut stock, &mut cash, &mut asked, &coming, &coming, &spent, &coming, &mut tolls);
    assert!((sum(&cash) + sum(&tolls) - sum(&spent)).abs() < 1e-9 * sum(&spent));
    assert!(tolls[town] >= 0.02 * 3.0 * carted - 1e-9);
    assert!(tolls.iter().all(|&t| t >= 0.0) && tolls[maker] == 0.0);
}

#[test]
fn lords_who_found_places_for_nothing_take_nothing() {
    let on = eager(24);
    let off = starts::apply(&on, &starts::find("no-dues").unwrap()).unwrap();
    let (mut with, mut without) = (Simulation::new(on).unwrap(), Simulation::new(off).unwrap());
    let mut alike = 0;
    for _ in 0..24 {
        let (a, b) = (with.step(), without.step());
        assert_eq!((b.laid_out, b.new_rents, b.new_rent_grain, b.tolls), (0.0, 0.0, 0.0, 0.0));
        // (nothing differs before the first place is founded)
        if b.new_villages + b.new_towns == 0 {
            assert_eq!(a, b);
            alike += 1;
        }
    }
    assert!((9..24).contains(&alike), "{alike}");
    let people = rules::people_by_location(&without.world.population, without.world.n_locations());
    assert!(sum(&people[102..]) > 0.0 && without.world.geo.toll.iter().all(|&t| t == 0.0));
}
