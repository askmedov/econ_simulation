//! The first people: families as they might be found around 1300, so that a
//! run needn't begin with everybody the same age.

use crate::conditions::Conditions;
use crate::country::Country;
use crate::life::{self, Moment};
use crate::luck::{Ask, Luck};
use crate::person::{Person, COARSE, FINE, HEALING, KEEPS, NOBODY, TEACHING, TRADES};
use crate::place::{Home, Place};
use crate::settings::{Settings, Tables};
use std::sync::Mutex;

/// How the first people are made up.
#[derive(Clone, Debug)]
pub struct Founding {
    /// The people of a village (from, to), and of a town; one place in
    /// `town_every` is a town.
    pub village: (usize, usize),
    pub town: usize,
    pub town_every: usize,
    /// Heads of a home are of these ages, fewer of each year than of the one
    /// before by `fewer_a_year`.
    pub heads: (i32, i32),
    pub fewer_a_year: f32,
    /// A wife is up to so many years younger, and at least `youngest_wife`.
    pub wife_younger: f32,
    pub youngest_wife: i32,
    /// From this age on, the chance a head has lost their spouse grows by
    /// `widowed_a_year`.
    pub widowed_from: i32,
    pub widowed_a_year: f32,
    /// Grown children have all left home by this age.
    pub gone_by: i32,
    /// The chance that a head's or their spouse's parents live in the place,
    /// if there is a couple of the right age.
    pub parents_here: f32,
    /// The shares of people in each trade.
    pub trades: [f32; TRADES],
    /// The share taught to read, of healers and of the others. (All teachers
    /// are.)
    pub healers_taught: f32,
    pub taught: f32,
    /// Homes hold about this many quarters' living in coins and this many
    /// pieces of goods a head, some much more.
    pub quarters_held: f32,
    pub goods_held: f32,
    /// How many quarters' living people would keep in coins (from, to).
    pub keep: (f32, f32),
}

impl Default for Founding {
    fn default() -> Founding {
        Founding {
            village: (300, 700),
            town: 2500,
            town_every: 25,
            heads: (20, 78),
            fewer_a_year: 0.03,
            wife_younger: 7.0,
            youngest_wife: 16,
            widowed_from: 30,
            widowed_a_year: 0.012,
            gone_by: 26,
            parents_here: 0.5,
            trades: [0.70, 0.08, 0.17, 0.02, 0.03, 0.0, 0.0, 0.0],
            healers_taught: 0.5,
            taught: 0.03,
            quarters_held: 2.5,
            goods_held: 10.0,
            keep: (2.0, 6.0),
        }
    }
}

/// Draws for one place, one after another.
struct Draws<'a> {
    luck: &'a Luck,
    place: u32,
    next: u32,
}

impl Draws<'_> {
    fn share(&mut self) -> f32 {
        self.next += 1;
        self.luck.draw(self.place, Ask::Founding, self.next)
    }

    fn chance(&mut self, chance: f32) -> bool {
        self.share() < chance
    }

    /// From `low` up to below `high`.
    fn whole(&mut self, low: i32, high: i32) -> i32 {
        low + (self.share() * (high - low) as f32) as i32
    }
}

impl Country {
    /// Founds a country of exactly `people` people, living in the same way as
    /// `conditions` for a while past.
    pub fn found(
        people: usize,
        founding: &Founding,
        settings: Settings,
        conditions: &Conditions,
        seed: u64,
        cores: usize,
    ) -> Country {
        // (a quarter that never comes, so that its luck is met nowhere else)
        let luck = Luck::new(seed, i32::MIN);
        let sizes = sizes(people, founding, &luck);
        // Numbers are given out place by place, from 1 (0 is nobody).
        let mut first = 1u32;
        let firsts: Vec<u32> = sizes
            .iter()
            .map(|&n| {
                let mine = first;
                first = first.checked_add(n as u32).expect("fewer than four billion people");
                mine
            })
            .collect();
        let mut places = vec![Place::default(); sizes.len()];
        let tables = Tables::new(&settings);
        let moment = Moment { settings: &settings, tables: &tables, luck, quarter: 0 };
        let work = Mutex::new(places.iter_mut().enumerate());
        std::thread::scope(|scope| {
            for _ in 0..cores.max(1) {
                scope.spawn(|| loop {
                    let next = work.lock().unwrap().next();
                    let Some((i, place)) = next else { break };
                    *place = found_place(i as u32, sizes[i], firsts[i], founding, conditions, &moment);
                    place.town = (i + 1) % founding.town_every == 0;
                });
            }
        });
        Country::new(places, settings, seed, first, cores)
    }
}

/// Splits `people` into villages and towns.
fn sizes(people: usize, founding: &Founding, luck: &Luck) -> Vec<usize> {
    let (small, large) = founding.village;
    let mut sizes = Vec::new();
    let mut left = people;
    while left > 0 {
        let i = sizes.len();
        let size = if (i + 1) % founding.town_every == 0 {
            founding.town
        } else {
            small + (luck.draw(i as u32, Ask::Founding, 0) * (large - small) as f32) as usize
        };
        // (what would be left over is too few for a village: it joins the last)
        let size = if left < size + small { left } else { size };
        sizes.push(size);
        left -= size;
    }
    sizes
}

fn found_place(
    number: u32,
    size: usize,
    first_id: u32,
    founding: &Founding,
    conditions: &Conditions,
    moment: &Moment,
) -> Place {
    let f = founding;
    let s = moment.settings;
    let mut draws = Draws { luck: &moment.luck, place: number, next: 0 };
    let mut place = Place::default();
    place.people.reserve_exact(size + size / 16);
    let next_id = |place: &Place| first_id + place.people.len() as u32;
    while place.people.len() < size {
        let room = size - place.people.len();
        let home = place.add_home(Home::default());
        let (low, high) = f.heads;
        let head_age = loop {
            let age = draws.whole(low, high + 1);
            if draws.chance((-f.fewer_a_year * (age - low) as f32).exp()) {
                break age;
            }
        };
        let trade = pick(&f.trades, draws.share());
        let mut head = someone(next_id(&place), head_age, home, trade, f, moment, &mut draws);
        head.female = false;
        let wife_age = (head_age - draws.whole(0, f.wife_younger as i32 + 1)).max(f.youngest_wife);
        let mut wife = someone(next_id(&place) + 1, wife_age, home, trade, f, moment, &mut draws);
        wife.female = true;
        let widowed = room < 2 || draws.chance((head_age - f.widowed_from).max(0) as f32 * f.widowed_a_year);
        let parents: Vec<usize> = if widowed {
            // One of the two is left.
            if draws.chance(0.5) {
                place.add_person(head);
            } else {
                place.add_person(Person { id: head.id, ..wife });
            }
            vec![place.people.len() - 1]
        } else {
            (head.spouse, wife.spouse) = (wife.id, head.id);
            place.add_person(head);
            place.add_person(wife);
            vec![place.people.len() - 2, place.people.len() - 1]
        };
        for &child in &parents {
            if draws.chance(f.parents_here) {
                give_parents(&mut place, child, &mut draws);
            }
        }

        // The children she may have had, those still living and at home.
        for ago in 0..=(wife_age - f.youngest_wife - 2) {
            if place.people.len() >= size {
                break;
            }
            let her_age = (wife_age - ago) as usize;
            let born = 1.0 - (1.0 - moment.tables.birth[her_age]).powi(4);
            let lived: f32 = (0..ago).map(|a| (1.0 - moment.tables.death[a as usize]).powi(4)).product();
            let at_home = 1.0 - ((ago - s.grown) as f32 / (f.gone_by - s.grown) as f32).clamp(0.0, 1.0);
            if draws.chance(born * lived * at_home) {
                let mut child = someone(next_id(&place), ago, home, trade, f, moment, &mut draws);
                for &parent in &parents {
                    let parent = &mut place.people[parent];
                    parent.children += 1;
                    *(if parent.female { &mut child.mother } else { &mut child.father }) = parent.id;
                }
                place.add_person(child);
            }
        }
    }

    // What the homes hold: a few hold much more than most.
    let mut need = vec![0.0f32; place.homes.len()];
    for p in &place.people {
        need[p.home as usize] += (p.years(0) as f32 / s.full_ration_age).clamp(s.baby_ration, 1.0);
    }
    let living = (conditions.food_price + conditions.firewood_price) as f32;
    for (home, need) in place.homes.iter_mut().zip(need) {
        let spread = (draws.share() + draws.share() + draws.share() - 1.5) * 2.0;
        home.coins = (need * living * f.quarters_held * spread.exp()) as i64;
        home.goods = (need * f.goods_held * spread.exp() * 100.0) as u32;
        home.food = (need * 1000.0 * draws.share()) as u32;
    }
    life::settle_in(&mut place, conditions, moment);
    place.households = place.homes.len() as u32;
    place.founded_with = place.households;
    place
}

/// Which of `shares` (that add up to about 1) a draw falls on.
fn pick(shares: &[f32], mut draw: f32) -> u8 {
    for (i, share) in shares.iter().enumerate() {
        if draw < *share {
            return i as u8;
        }
        draw -= share;
    }
    0
}

/// Somebody of `years`, with traits, health and experience of their own.
fn someone(id: u32, years: i32, home: u16, trade: u8, f: &Founding, moment: &Moment, draws: &mut Draws) -> Person {
    let s = moment.settings;
    let age = years * 4 + draws.whole(0, 4);
    let grown_for = age - s.grown * 4;
    let taught = match trade as usize {
        TEACHING => 1.0,
        HEALING => f.healers_taught,
        _ => f.taught,
    };
    let taught = years >= s.grown && draws.chance(taught);
    let mut person = Person {
        id,
        born: -age as i16,
        came: -age as i16,
        since: if grown_for > 0 { -draws.whole(0, grown_for + 1) } else { -grown_for } as i16,
        home,
        health: (moment.tables.sound_health[years as usize] * (0.85 + 0.15 * draws.share()) * FINE) as u16,
        trade,
        schooling: if taught { draws.whole(3 * 4, 8 * 4) as u8 } else { 0 },
        female: draws.chance(0.5),
        reads: taught,
        mother: NOBODY,
        father: NOBODY,
        spouse: NOBODY,
        rests: (s.usual_rest * COARSE + 0.5) as u8,
        ..Person::default()
    };
    person.keeps = ((f.keep.0 + (f.keep.1 - f.keep.0) * draws.share()) * KEEPS) as u8;
    person.set_traits(std::array::from_fn(|_| draws.whole(0, 256) as u8));
    person
}

/// Makes a couple already in the place the parents of `child`, if luck finds
/// one of the right age.
fn give_parents(place: &mut Place, child: usize, draws: &mut Draws) {
    let born = place.people[child].born as i32;
    let id = place.people[child].id;
    for _ in 0..8 {
        let at = draws.whole(0, place.people.len() as i32) as usize;
        let mother = &place.people[at];
        let her_age = (born - mother.born as i32) / 4; // when the child was born
        if !mother.female || mother.spouse == NOBODY || mother.home == place.people[child].home {
            continue;
        }
        if !(17..=43).contains(&her_age) {
            continue;
        }
        let (mother, father) = (mother.id, mother.spouse);
        for p in place.people.iter_mut().filter(|p| p.id == mother || p.id == father) {
            p.children += 1;
        }
        let child = &mut place.people[child];
        debug_assert_eq!(child.id, id);
        (child.mother, child.father) = (mother, father);
        return;
    }
}
