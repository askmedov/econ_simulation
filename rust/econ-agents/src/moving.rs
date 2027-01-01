//! Moving from one place to another.
//!
//! A place has heard of eight others: its neighbours, the nearest town, and
//! some far off that change with the news. Each quarter its people weigh
//! about three of them (`decide`), as they were last quarter: news takes time
//! to travel, and so no place has to wait for another.
//!
//! Those who have made up their mind `ask`. Once every place has decided,
//! `promise_homes` settles who may go, with a home to live in and work to do, and they set out as the next quarter
//! begins (`come_and_go`). By then every place is about to be gone over again
//! anyway: to do so one more time, for the few who move, took about a fifth
//! of the whole quarter.

use crate::conditions::{Answer, Conditions, LeftOffice};
use crate::decide::{Around, Weighing};
use crate::finding::Named;
use crate::life::{Moment, Notes};
use crate::luck::{Ask, Luck};
use crate::person::{Person, Words, FARMING, HEALING, NOBODY, NOTHING, NO_OFFICE, TEACHING, TRADES};
use crate::place::{Home, Place, LODGERS_A_HOME, MOST_HOMES};
use crate::satisfaction::{esteem, well};
use crate::settings::Settings;
use std::collections::HashSet;

/// How many places one has heard of. The first few are neighbours, then
/// comes the nearest town, then those far off.
pub const HEARD: usize = 8;
const NEAR: usize = 4;
const TOWN: usize = 4;
const FAR: usize = 5;

/// What others hear of a place: how it was last quarter.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct View {
    pay: [f32; TRADES],
    food_price: f32,
    firewood_price: f32,
    goods_price: f32,
    open: [bool; TRADES],
    /// Whether newcomers can have a home, and those who come alone a room.
    homes: bool,
    rooms: bool,
    /// As in `decide::Life`.
    well: f32,
    danger: f32,
    levy: f32,
    rest_gives: f32,
    people: u32,
}

impl View {
    pub fn of(place: &Place, conditions: &Conditions, s: &Settings) -> View {
        let (let_in, homes) = (conditions.newcomers > 0, conditions.homes > 0);
        View {
            pay: place.told_pay,
            food_price: conditions.food_price as f32,
            firewood_price: conditions.firewood_price as f32,
            goods_price: conditions.goods_price as f32,
            open: conditions.openings.map(|n| n > 0),
            homes: let_in && homes,
            rooms: let_in && (homes || rooms_left(place.lodgers) > 0),
            well: well(conditions.illness, s),
            danger: 0.5 * conditions.danger,
            levy: conditions.levy,
            rest_gives: conditions.rest_gives,
            people: place.people.len() as u32,
        }
    }
}

/// Rooms still free in the houses that take lodgers in.
fn rooms_left(lodgers: u32) -> u32 {
    lodgers.next_multiple_of(LODGERS_A_HOME) - lodgers
}

/// Where places lie, in steps (as far as from one place to the next, when they
/// are spread evenly).
#[derive(Clone, Debug, Default)]
pub(crate) struct Map {
    at: Vec<(f32, f32)>,
    /// Their numbers from west to east.
    by_east: Vec<u32>,
}

impl Map {
    /// Row by row on a square, one step from each other.
    pub fn even(places: usize) -> Map {
        let across = ((places as f64).sqrt().ceil() as usize).max(1);
        Map::new((0..places).map(|i| ((i % across) as f32, (i / across) as f32)).collect())
    }

    pub fn new(at: Vec<(f32, f32)>) -> Map {
        let mut by_east: Vec<u32> = (0..at.len() as u32).collect();
        by_east.sort_by(|&a, &b| at[a as usize].0.total_cmp(&at[b as usize].0).then(a.cmp(&b)));
        Map { at, by_east }
    }

    pub fn add(&mut self, at: (f32, f32)) {
        let after = self.by_east.partition_point(|&other| self.at[other as usize].0 <= at.0);
        self.by_east.insert(after, self.at.len() as u32);
        self.at.push(at);
    }

    pub fn distance(&self, a: usize, b: usize) -> f32 {
        let (a, b) = (self.at[a], self.at[b]);
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }

    /// The `n` places nearest to `from`, nearest first.
    fn near(&self, from: usize, n: usize) -> Vec<usize> {
        let east = |i: usize| self.at[i].0;
        let here = self.by_east.partition_point(|&i| (east(i as usize), i as usize) < (east(from), from));
        let mut near: Vec<(f32, usize)> = Vec::new();
        // Westward and eastward, until all that is left is further off in that
        // direction alone.
        let mut look = |numbers: &mut dyn Iterator<Item = &u32>| {
            for to in numbers.map(|&to| to as usize) {
                let far = |near: &[(f32, usize)]| if near.len() < n { f32::INFINITY } else { near[n - 1].0 };
                if (east(to) - east(from)).abs() > far(&near) {
                    break;
                }
                let found = (self.distance(from, to), to);
                let at = near.partition_point(|x| x < &found);
                near.insert(at, found);
                near.truncate(n);
            }
        };
        look(&mut self.by_east[here + 1..].iter());
        look(&mut self.by_east[..here].iter().rev());
        near.into_iter().map(|x| x.1).collect()
    }
}

/// Fills in whom each place hears of at the start.
pub(crate) fn acquaint(places: &mut [Place], views: &[View], map: &Map, luck: &Luck) {
    let towns: Vec<usize> = (0..places.len()).filter(|&i| places[i].town).collect();
    for (number, place) in places.iter_mut().enumerate() {
        place.heard = heard_of(number, &towns, views, map, luck);
    }
}

/// Whom one place hears of. A place it has nobody to fill with is its own.
fn heard_of(number: usize, towns: &[usize], views: &[View], map: &Map, luck: &Luck) -> [u32; HEARD] {
    let mut heard = [number as u32; HEARD];
    let near = map.near(number, NEAR + 1);
    heard.iter_mut().zip(near.iter().take(NEAR)).for_each(|(heard, &to)| *heard = to as u32);
    let nearest = towns
        .iter()
        .copied()
        .filter(|&town| town != number && !near.iter().take(NEAR).any(|&known| known == town))
        .min_by(|&a, &b| map.distance(number, a).total_cmp(&map.distance(number, b)));
    if let Some(to) = nearest.or_else(|| near.get(NEAR).copied()) {
        heard[TOWN] = to as u32;
    }
    (FAR..HEARD).for_each(|slot| heard[slot] = far_off(number, slot, views, luck));
    heard
}

/// Tells of the last place, which is new: it hears of others, and those it is
/// nearer to than one of their neighbours hear of it.
pub(crate) fn tell_of_the_new(places: &mut [Place], views: &[View], map: &Map, luck: &Luck) {
    let new = places.len() - 1;
    let towns: Vec<usize> = (0..new).filter(|&i| places[i].town).collect();
    for (number, place) in places[..new].iter_mut().enumerate() {
        // (one that has fewer neighbours has its own number there)
        let far = |slot: usize| match place.heard[slot] as usize {
            itself if itself == number => f32::INFINITY,
            to => map.distance(number, to),
        };
        let furthest = (0..NEAR).max_by(|&a, &b| far(a).total_cmp(&far(b))).expect("there are some");
        if map.distance(number, new) < far(furthest) {
            place.heard[furthest] = new as u32;
            // (what was talked of there before is forgotten)
            for p in place.people.iter_mut().filter(|p| p.mind == MOVES + furthest as u8) {
                (p.mind, p.urge) = (0, 0);
            }
        }
    }
    places[new].heard = heard_of(new, &towns, views, map, luck);
}

/// A place far off that people talk of: the largest of three that luck picks.
fn far_off(number: usize, slot: usize, views: &[View], luck: &Luck) -> u32 {
    let draw = |i: usize| (luck.draw(number as u32, Ask::Hear, (slot * 3 + i) as u32) * views.len() as f32) as usize;
    let picks = std::array::from_fn::<usize, 3, _>(|i| draw(i).min(views.len() - 1));
    let largest = picks.into_iter().filter(|&to| to != number).max_by_key(|&to| (views[to].people, to));
    largest.unwrap_or(number) as u32
}

/// Every other quarter there is news of another place far off, in place of the
/// one talked of longest. Gives where it stands among those heard of.
pub(crate) fn news(place: &mut Place, around: &Around, moment: &Moment) -> Option<usize> {
    if moment.quarter % 2 != 0 {
        return None;
    }
    let slot = FAR + (moment.quarter / 2) as usize % (HEARD - FAR);
    place.heard[slot] = far_off(around.number, slot, around.views, &moment.luck);
    Some(slot)
}

/// What moving to each place heard of would change, as tables to be looked up
/// by several people at once.
pub(crate) struct Offers {
    /// By place and trade: pay in their own trade, or 0 if it has no opening.
    pub pay: [f32; HEARD * 8],
    /// By place, for those who don't read and those who do: the best paid trade
    /// with an opening, what it pays, how much more schooling does in it, and
    /// how it is looked up to.
    pub new_trade: [u8; HEARD * 2],
    pub new_pay: [f32; HEARD * 2],
    pub new_does: [f32; HEARD * 2],
    pub new_esteem: [f32; HEARD * 2],
    // By place:
    /// The cost of living (and 1 over it) and what others at home would earn,
    /// against here.
    pub living: [f32; HEARD],
    pub one_living: [f32; HEARD],
    pub others: [f32; HEARD],
    pub one_price: [f32; HEARD],
    /// Farthings a head for the journey, and how unknown it is (0 to 1).
    pub journey: [f32; HEARD],
    pub unknown: [f32; HEARD],
    /// As in `decide::Life`.
    pub well: [f32; HEARD],
    pub danger: [f32; HEARD],
    /// By what share less is taken of people's pay there than here.
    pub freer: [f32; HEARD],
    /// What a day's rest gives there.
    pub rest_gives: [f32; HEARD],
    /// The share of new couples who find no home here and would there.
    pub homes_to_marry: [f32; HEARD],
    /// 1 if it has homes to be had, a half if only rooms.
    pub can: [f32; HEARD],
    /// Whether any has.
    pub any: bool,
}

impl Offers {
    /// Nowhere to go.
    pub fn none() -> Offers {
        Offers {
            pay: [0.0; HEARD * 8],
            new_trade: [FARMING as u8; HEARD * 2],
            new_pay: [0.0; HEARD * 2],
            new_does: [0.0; HEARD * 2],
            new_esteem: [0.0; HEARD * 2],
            living: [1.0; HEARD],
            one_living: [1.0; HEARD],
            others: [1.0; HEARD],
            one_price: [0.0; HEARD],
            journey: [0.0; HEARD],
            unknown: [0.0; HEARD],
            well: [1.0; HEARD],
            danger: [0.0; HEARD],
            freer: [0.0; HEARD],
            rest_gives: [1.0; HEARD],
            homes_to_marry: [0.0; HEARD],
            can: [0.0; HEARD],
            any: false,
        }
    }

    pub fn of(place: &Place, conditions: &Conditions, around: &Around, s: &Settings) -> Offers {
        let mut offers = Offers::none();
        let paid = |pay: &[f32; TRADES]| pay.iter().zip(place.workers).map(|(pay, n)| pay * n as f32).sum::<f32>();
        let paid_here = paid(&place.told_pay).max(1.0);
        let looked_up_to = esteem(&place.told_pay);
        let living_here = (conditions.food_price + conditions.firewood_price).max(1) as f32;
        for (slot, &to) in place.heard.iter().enumerate() {
            let view = &around.views[to as usize];
            if to as usize == around.number || !view.rooms {
                continue;
            }
            let open = |t: &usize| *t == FARMING || view.open[*t];
            (0..TRADES).filter(open).for_each(|t| offers.pay[slot * 8 + t] = view.pay[t]);
            for reads in [false, true] {
                // (a stranger who doesn't read isn't taken for a healer)
                let learned = |t: &usize| *t == HEALING || *t == TEACHING;
                let can = (0..TRADES).filter(open).filter(|t| reads || !learned(t));
                let best = can.max_by(|&a, &b| view.pay[a].total_cmp(&view.pay[b]).then(b.cmp(&a)));
                let (best, at) = (best.expect("one can always farm"), slot * 2 + reads as usize);
                offers.new_trade[at] = best as u8;
                offers.new_pay[at] = view.pay[best];
                offers.new_does[at] = s.schooling_does[best];
                offers.new_esteem[at] = looked_up_to[best];
            }
            offers.living[slot] = (view.food_price + view.firewood_price).max(1.0) / living_here;
            offers.one_living[slot] = 1.0 / offers.living[slot];
            // (a wife or husband takes up a new trade there too, if it is better)
            let anew = offers.new_pay[slot * 2] * s.beginner_earns();
            offers.others[slot] = paid(&std::array::from_fn(|t| offers.pay[slot * 8 + t].max(anew))) / paid_here;
            offers.one_price[slot] = 1.0 / view.goods_price.max(1.0);
            let distance = around.map.distance(around.number, to as usize);
            offers.journey[slot] = (s.journey * distance).min(s.journey_most).round();
            offers.unknown[slot] = distance / (distance + s.half_unknown);
            (offers.well[slot], offers.danger[slot]) = (view.well, view.danger);
            offers.rest_gives[slot] = view.rest_gives;
            let taken = if conditions.levy > 0.0 { view.levy / conditions.levy } else { 1.0 };
            offers.freer[slot] = (1.0 - taken).max(0.0);
            offers.homes_to_marry[slot] = if view.homes { place.short_of_homes } else { 0.0 };
            offers.can[slot] = if view.homes { 1.0 } else { 0.5 };
            offers.any = true;
        }
        offers
    }
}

/// Those of a place who asked to move, with all that is needed to work out
/// who goes and with what.
#[derive(Clone, Debug, Default)]
pub(crate) struct Asking {
    requests: Vec<Request>,
    /// Everybody in the homes of those who ask, with their number in the place.
    members: Vec<(u32, Person)>,
}

#[derive(Clone, Copy, Debug)]
struct Request {
    person: u32,
    spouse: u32,
    /// The home they would leave, by number and as it is.
    from: u16,
    home: Home,
    to: u32,
    /// The trades they and their spouse would take up there.
    trades: [u8; 2],
    /// Whether they would come alone, and so need no more than a room.
    alone: bool,
    /// Farthings a head for the journey.
    journey: i64,
    /// Whether there is a home for them.
    granted: bool,
}

/// People who go together, with their share of the home they leave.
#[derive(Clone, Debug, Default)]
pub(crate) struct Party {
    people: Vec<Person>,
    coins: i64,
    food: u32,
    goods: u32,
    /// Farthings the journey costs them, out of those coins.
    journey: i64,
    /// Whether they will lodge with others.
    lodges: bool,
}

/// Those who have made up their mind to move ask to, if their wife or husband
/// agrees and they can pay the journey.
pub(crate) fn ask(place: &mut Place, moment: &Moment, notes: &mut Notes, answer: &mut Answer) {
    let s = moment.settings;
    let Place { people, homes, asking, .. } = place;
    // (Whoever asked before and got no home asks again, if still minded to.)
    asking.requests.clear();
    asking.members.clear();
    // (Those who have just married have other things on their mind.)
    notes.asking_move.retain(|&number| people[number as usize].mind >= MOVES);
    let Some(weighed) = notes.weighed.as_ref().filter(|_| !notes.asking_move.is_empty()) else { return };
    let marked = &mut notes.marked;
    marked.clear();
    marked.resize(homes.len(), false);
    notes.asking_move.iter().for_each(|&number| marked[people[number as usize].home as usize] = true);
    let at_home = people.iter().enumerate().filter(|(_, p)| marked[p.home as usize]);
    asking.members.extend(at_home.map(|(number, p)| (number as u32, *p)));

    let mut asked = HashSet::new();
    for &number in &notes.asking_move {
        let p = people[number as usize];
        // (a couple asks once, for whichever of them comes first)
        if asked.contains(&p.spouse) {
            continue;
        }
        let slot = (p.mind - MOVES) as usize;
        let home = &homes[p.home as usize];
        let offers = &weighed.offers;
        let journey = offers.journey[slot] as i64;
        if home.coins < journey * home.members as i64 {
            continue;
        }
        let trade_there = |p: &Person| {
            let words = Words::<f32>::of(std::slice::from_ref(p));
            let weighing = Weighing::of(&words, &notes.homes[p.home as usize], weighed, &place.usual, moment);
            weighing.trade_there(p.trade, slot, offers)
        };
        let mut trades = [trade_there(&p), FARMING as u8];
        if p.spouse != NOBODY {
            let mut with = notes.at_home.of(p.home).map(|other| &people[other]);
            let spouse = with.find(|q| q.id == p.spouse).expect("couples live together");
            trades[1] = trade_there(spouse);
            let words = Words::<f32>::of(std::slice::from_ref(spouse));
            let weighing = Weighing::of(&words, &notes.homes[p.home as usize], weighed, &place.usual, moment);
            let gain = weighing.gain_of_moving(slot as u32, offers);
            if gain < -s.objects * weighing.threshold {
                // Talked out of it, for now. (Those who go forget their
                // urge, so the copy among the members needn't know.)
                let urge = &mut people[number as usize].urge;
                *urge = (*urge as f32 * s.urge_carried) as u16;
                answer.objected += 1;
                continue;
            }
        }
        // (With children at home it can depend on who else goes who takes them
        // along. Only the first to ask can be sure to go alone.)
        let children = home.members > home.grown;
        let from = s.grown * 4;
        let small = |q: &Person| q.age(moment.quarter) < from && (q.mother == p.id || q.father == p.id);
        let sure = !children
            || home.grown > 1
                && !asking.requests.iter().rev().any(|r| r.from == p.home)
                && !notes.at_home.of(p.home).any(|other| small(&people[other]));
        let to = place.heard[slot];
        asked.insert(p.id);
        asking.requests.push(Request {
            person: p.id,
            spouse: p.spouse,
            from: p.home,
            home: *home,
            to,
            trades,
            alone: p.spouse == NOBODY && sure,
            journey,
            granted: false,
        });
    }
    answer.wanted_to_go = asking.requests.len() as u32;
}

impl Asking {
    /// Those who go, in the order they asked: where to and in what party, and
    /// the numbers they have in the place, lowest first. `quarter` is the one
    /// in which they asked.
    ///
    /// A wife or husband and their small children go along, with their share
    /// of what the home holds.
    fn going(&self, quarter: i32, s: &Settings) -> (Vec<(&Request, Party)>, Vec<u32>) {
        let is_grown = |p: &Person| p.age(quarter) >= s.grown * 4;
        let requests = self.requests.iter().filter(|r| r.granted);
        let mut parties: Vec<(&Request, Party)> = requests.map(|r| (r, Party::default())).collect();
        // Those who leave the same home, side by side in the order they asked.
        let mut by_home: Vec<(u16, usize)> = parties.iter().enumerate().map(|(i, (r, _))| (r.from, i)).collect();
        by_home.sort_unstable();
        let mut all_go = vec![false; parties.len()];
        for of_home in by_home.chunk_by(|a, b| a.0 == b.0) {
            let mut gone = 0;
            for &(_, i) in of_home {
                // If no grown person would be left at home, nobody is.
                gone += parties[i].0.grown();
                all_go[i] = parties[i].0.home.grown == gone;
            }
        }
        let mut numbers = Vec::new();
        for (number, p) in &self.members {
            let of_home = &by_home[by_home.partition_point(|x| x.0 < p.home)..];
            let with = of_home.iter().take_while(|x| x.0 == p.home).map(|x| x.1).find(|&i| {
                let r = parties[i].0;
                let theirs = |id: u32| id != NOBODY && (id == r.person || id == r.spouse);
                all_go[i] || theirs(p.id) || (!is_grown(p) && (theirs(p.mother) || theirs(p.father)))
            });
            if let Some(with) = with {
                parties[with].1.people.push(*p);
                numbers.push(*number);
            }
        }
        for of_home in by_home.chunk_by(|a, b| a.0 == b.0) {
            let mut left = parties[of_home[0].1].0.home;
            for &(_, i) in of_home {
                let (request, party) = &mut parties[i];
                let (n, of) = (party.people.len() as i64, left.members as i64);
                let share = |x: i64| x * n / of;
                party.coins = share(left.coins);
                party.food = share(left.food as i64) as u32;
                party.goods = share(left.goods as i64) as u32;
                // (Another who goes may leave them a farthing short.)
                party.journey = (request.journey * n).min(party.coins);
                party.lodges = request.alone && n == 1;
                party.take_from(&mut left);
            }
        }
        (parties, numbers)
    }
}

impl Request {
    /// How many grown people it is for.
    fn grown(&self) -> u16 {
        if self.spouse == NOBODY {
            1
        } else {
            2
        }
    }
}

impl Party {
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    fn take_from(&self, home: &mut Home) {
        home.members -= self.people.len() as u16;
        home.coins -= self.coins;
        home.food -= self.food;
        home.goods -= self.goods;
    }
}

/// `Person::mind` for the first of the places heard of.
pub(crate) const MOVES: u8 = TRADES as u8 + 1;

/// What a place still has for newcomers.
struct Room {
    /// How many are let in, and how many homes there may be numbers for.
    newcomers: u32,
    numbers: usize,
    homes: u32,
    rooms: u32,
    openings: [u32; TRADES],
}

impl Room {
    fn of(place: &Place, conditions: &Conditions, answer: &Answer) -> Room {
        Room {
            newcomers: conditions.newcomers,
            numbers: MOST_HOMES - place.homes.len(),
            homes: conditions.homes - answer.new_homes,
            rooms: rooms_left(place.lodgers),
            openings: place.openings_left,
        }
    }

    fn has(&self, trade: u8) -> bool {
        trade as usize == FARMING || self.openings[trade as usize] > 0
    }

    /// Gives them a home (or a room, if they come alone) and the work they
    /// come for, if there still are both.
    fn take_in(&mut self, request: &Request) -> bool {
        let to_live_in = self.homes > 0 || request.alone && self.rooms > 0;
        if self.newcomers == 0 || self.numbers == 0 || !to_live_in || !self.has(request.trades[0]) {
            return false;
        }
        self.newcomers -= 1;
        self.numbers -= 1;
        if !request.alone {
            self.homes -= 1;
        } else if self.rooms > 0 {
            self.rooms -= 1;
        } else {
            (self.homes, self.rooms) = (self.homes - 1, LODGERS_A_HOME - 1);
        }
        self.work(request.trades[0]);
        true
    }

    /// Takes an opening in a trade, or else the land has to do.
    fn work(&mut self, trade: u8) -> u8 {
        if !self.has(trade) {
            return FARMING as u8;
        }
        if trade as usize != FARMING {
            self.openings[trade as usize] -= 1;
        }
        trade
    }
}

/// Homes and openings are promised, place by place, to whoever luck puts
/// first. Those who get none stay where they are, and may ask again. Those who
/// do are expected where they are going.
pub(crate) fn promise_homes(places: &mut [Place], conditions: &[Conditions], answers: &[Answer], moment: &Moment) {
    let mut queue: Vec<(u32, u32, u32, u32)> = Vec::new();
    for (from, place) in places.iter().enumerate() {
        queue.extend(place.asking.requests.iter().enumerate().map(|(i, r)| {
            let turn = (moment.luck.draw(r.person, Ask::Turn, 1) * (1 << 24) as f32) as u32;
            (r.to, turn, from as u32, i as u32)
        }));
    }
    queue.sort_unstable();
    for to_one in queue.chunk_by(|a, b| a.0 == b.0) {
        let to = to_one[0].0 as usize;
        let mut room = Room::of(&places[to], &conditions[to], &answers[to]);
        for &(_, _, from, i) in to_one {
            let request = &mut places[from as usize].asking.requests[i as usize];
            request.granted = room.take_in(request);
        }
        // The others who come along take what openings are left.
        for &(_, _, from, i) in to_one {
            let request = &mut places[from as usize].asking.requests[i as usize];
            if request.granted && request.spouse != NOBODY {
                request.trades[1] = room.work(request.trades[1]);
            }
        }
        places[to].openings_left = room.openings;
    }
    for from in 0..places.len() {
        if places[from].asking.requests.is_empty() {
            continue;
        }
        let asking = std::mem::take(&mut places[from].asking);
        for (request, mut party) in asking.going(moment.quarter, moment.settings).0 {
            let there = &mut places[request.to as usize];
            there.wives += party.people.iter().filter(|p| p.female && p.spouse != NOBODY).count() as u32;
            let homes = |lodgers: u32| lodgers.div_ceil(LODGERS_A_HOME);
            if party.lodges {
                there.households += homes(there.lodgers + 1) - homes(there.lodgers);
                there.lodgers += 1;
            } else {
                there.households += 1;
            }
            let quarter = moment.quarter + 1;
            for p in &mut party.people {
                let trade = if p.id == request.person {
                    request.trades[0]
                } else if p.id == request.spouse {
                    request.trades[1]
                } else if p.age(quarter) >= moment.settings.grown * 4 && !there.take_opening(p.trade) {
                    // (a child who is grown by the time they come)
                    FARMING as u8
                } else {
                    p.trade
                };
                if p.age(quarter) >= moment.settings.grown * 4 {
                    // (its place is taken from now on)
                    there.apprentices[trade as usize] += (trade as usize != FARMING) as u32;
                    if trade != p.trade {
                        (p.trade, p.since) = (trade, quarter as i16);
                    }
                }
            }
            there.expected.push(party);
        }
        places[from].asking = asking;
    }
}

impl Place {
    /// Takes one of the openings left in a trade, if there is any.
    fn take_opening(&mut self, trade: u8) -> bool {
        let left = &mut self.openings_left[trade as usize];
        let has = trade as usize == FARMING || *left > 0;
        *left = left.saturating_sub(1);
        has
    }
}

/// As a quarter begins, those with a home to go to leave, and those expected
/// move in, to the work they were promised.
pub(crate) fn come_and_go(place: &mut Place, moment: &Moment, named: &mut Named, answer: &mut Answer) {
    let asking = std::mem::take(&mut place.asking);
    let (parties, numbers) = asking.going(moment.quarter - 1, moment.settings);
    let expected = std::mem::take(&mut place.expected);
    if parties.is_empty() && expected.is_empty() {
        place.asking = asking;
        return;
    }

    for (request, party) in &parties {
        party.take_from(&mut place.homes[request.from as usize]);
        answer.went += party.people.len() as u32;
        answer.journeys += party.journey;
        answer.took_along += party.coins - party.journey;
    }
    // (Somebody may have been given an office after they had asked to go.)
    for p in numbers.iter().map(|&number| &place.people[number as usize]).filter(|p| p.office != NO_OFFICE) {
        answer.left_office.push(LeftOffice { person: *p, died: false });
    }
    // (The last in the list takes the room of each: from the back, so that
    // the numbers still to come stay right.)
    for &number in numbers.iter().rev() {
        place.people.swap_remove(number as usize);
    }

    let staying = place.people.len();
    let mut empty = 0;
    for party in expected {
        while empty < place.homes.len() && place.homes[empty].members > 0 {
            empty += 1;
        }
        // (who is grown, and what they need, is reckoned with everybody's)
        let (coins, members) = (party.coins - party.journey, party.people.len() as u16);
        let home =
            Home { coins, food: party.food, goods: party.goods, members, lodges: party.lodges, ..Home::default() };
        let number = if empty < place.homes.len() { empty as u16 } else { place.add_home(Home::default()) };
        place.homes[number as usize] = home;
        answer.came += members as u32;
        answer.brought += coins;
        for mut p in party.people {
            (p.home, p.mind, p.urge, p.children, p.came) = (number, 0, 0, 0, moment.quarter as i16);
            // (school, master, office and those who governed are left behind)
            (p.busy, p.office, p.grievance) = (NOTHING, NO_OFFICE, 0);
            place.add_person(p);
        }
    }

    // People count the children who live in their place: those who left no
    // longer, and those who came from now on.
    let (stayed, came) = place.people.split_at_mut(staying);
    let names = |p: &Person| [p.id, p.mother, p.father];
    let gone: Vec<&Person> = parties.iter().flat_map(|(_, party)| &party.people).collect();
    named.fill_with_kin(gone.iter().map(|p| names(p)));
    for p in stayed.iter_mut().filter(|_| !gone.is_empty()) {
        p.children -= named.noted(p.id).filter(|&i| child_of(gone[i], p)).count() as u8;
    }
    if came.is_empty() {
        return;
    }
    named.fill_with_kin(came.iter().map(names));
    for p in stayed {
        if named.may_have_any(names(p)) {
            let theirs = named.noted(p.id).filter(|&i| child_of(&came[i], p)).count();
            p.children = p.children.saturating_add(theirs as u8);
            for parent in [p.mother, p.father] {
                for i in named.noted(parent) {
                    came[i].children = came[i].children.saturating_add((came[i].id == parent) as u8);
                }
            }
        }
    }
    for at in 0..came.len() {
        let theirs = named.noted(came[at].id).filter(|&i| child_of(&came[i], &came[at])).count();
        came[at].children = came[at].children.saturating_add(theirs as u8);
    }
}

fn child_of(child: &Person, p: &Person) -> bool {
    child.mother == p.id || child.father == p.id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_the_nearest_and_stay_on_the_map() {
        let map = Map::even(23); // five across, the last row three long
        assert_eq!(map.near(12, 4), [7, 11, 13, 17]);
        assert_eq!(map.near(0, 5), [1, 5, 6, 2, 10]);
        assert_eq!(map.near(22, 3), [17, 21, 16]);
        assert_eq!((map.distance(0, 1), map.distance(4, 5), map.distance(0, 18)), (1.0, 17f32.sqrt(), 18f32.sqrt()));
        assert!(Map::even(1).near(0, 4).is_empty());
    }

    #[test]
    fn the_nearest_are_found_wherever_places_lie() {
        let luck = Luck::new(3, 0);
        let at = |i: u32| (luck.draw(i, Ask::Founding, 0) * 9.0, (luck.draw(i, Ask::Founding, 1) * 40.0).floor());
        let mut map = Map::new((0..150).map(at).collect());
        (150..300).for_each(|i| map.add(at(i)));
        for from in 0..300 {
            let mut all: Vec<(f32, usize)> =
                (0..300).filter(|&to| to != from).map(|to| (map.distance(from, to), to)).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            assert!(map.near(from, 6).into_iter().eq(all[..6].iter().map(|x| x.1)));
        }
    }
}
