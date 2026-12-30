//! Moving from one place to another.
//!
//! A place has heard of eight others: its neighbours, the nearest town, and
//! some far off that change with the news. Each quarter its people weigh
//! about three of them (`decide`), as they were last quarter: news takes time
//! to travel, and so no place has to wait for another.
//!
//! Those who have made up their mind `ask`. Once every place has decided,
//! `promise_homes` settles who may go, and they set out as the next quarter
//! begins (`come_and_go`). By then every place is about to be gone over again
//! anyway: to do so one more time, for the few who move, took about a fifth
//! of the whole quarter.

use crate::conditions::{Answer, Conditions};
use crate::decide::{Around, Weighing};
use crate::life::{Moment, Notes};
use crate::luck::{Ask, Luck};
use crate::person::{Person, Words, FARMING, NOBODY, NOTHING, TRADES};
use crate::place::{Home, Place, MOST_HOMES};
use crate::settings::Settings;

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
    homes: bool,
    people: u32,
}

impl View {
    pub fn of(place: &Place, conditions: &Conditions) -> View {
        View {
            pay: place.told_pay,
            food_price: conditions.food_price as f32,
            firewood_price: conditions.firewood_price as f32,
            goods_price: conditions.goods_price as f32,
            open: conditions.openings.map(|n| n > 0),
            homes: conditions.homes > 0,
            people: place.people.len() as u32,
        }
    }
}

/// Where places lie: row by row on a square map, one step from each other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Map {
    places: usize,
    across: usize,
}

impl Map {
    pub fn new(places: usize) -> Map {
        Map { places, across: ((places as f64).sqrt().ceil() as usize).max(1) }
    }

    pub fn distance(&self, a: usize, b: usize) -> f32 {
        let apart = |a: usize, b: usize| a.abs_diff(b) as f32;
        let (east, south) = (apart(a % self.across, b % self.across), apart(a / self.across, b / self.across));
        (east * east + south * south).sqrt()
    }

    /// The nearest places to `from`, nearest first.
    fn near(&self, from: usize) -> impl Iterator<Item = usize> + '_ {
        const STEPS: [(isize, isize); 12] =
            [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1), (-2, 0), (2, 0), (0, -2), (0, 2)];
        let (x, y) = ((from % self.across) as isize, (from / self.across) as isize);
        STEPS.iter().filter_map(move |(east, south)| {
            let (x, y) = (x + east, y + south);
            let to = y * self.across as isize + x;
            ((0..self.across as isize).contains(&x) && y >= 0 && to < self.places as isize).then_some(to as usize)
        })
    }
}

/// Fills in whom each place hears of at the start. A place it has nobody to
/// fill with is its own.
pub(crate) fn acquaint(places: &mut [Place], views: &[View], map: &Map, luck: &Luck) {
    let towns: Vec<usize> = (0..places.len()).filter(|&i| places[i].town).collect();
    for (number, place) in places.iter_mut().enumerate() {
        place.heard = [number as u32; HEARD];
        let mut near = map.near(number);
        for (slot, to) in (0..NEAR).zip(&mut near) {
            place.heard[slot] = to as u32;
        }
        let known = place.heard;
        let nearest = towns
            .iter()
            .copied()
            .filter(|&town| town != number && !known.contains(&(town as u32)))
            .min_by(|&a, &b| map.distance(number, a).total_cmp(&map.distance(number, b)));
        if let Some(to) = nearest.or_else(|| near.next()) {
            place.heard[TOWN] = to as u32;
        }
        (FAR..HEARD).for_each(|slot| place.heard[slot] = far_off(number, slot, views, luck));
    }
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
    /// By place and trade: pay in their own trade if there is an opening in
    /// it, or else pay in farming, less than 0 to tell the two apart.
    pub pay: [f32; HEARD * 8],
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
    /// 1 if it has homes to be had.
    pub can: [f32; HEARD],
    /// Whether any has.
    pub any: bool,
}

impl Offers {
    pub fn of(place: &Place, conditions: &Conditions, around: &Around, s: &Settings) -> Offers {
        let mut offers = Offers {
            pay: [0.0; HEARD * 8],
            living: [1.0; HEARD],
            one_living: [1.0; HEARD],
            others: [1.0; HEARD],
            one_price: [0.0; HEARD],
            journey: [0.0; HEARD],
            unknown: [0.0; HEARD],
            can: [0.0; HEARD],
            any: false,
        };
        let paid = |pay: &[f32; TRADES]| pay.iter().zip(place.workers).map(|(pay, n)| pay * n as f32).sum::<f32>();
        let paid_here = paid(&place.told_pay).max(1.0);
        let living_here = (conditions.food_price + conditions.firewood_price).max(1) as f32;
        for (slot, &to) in place.heard.iter().enumerate() {
            let view = &around.views[to as usize];
            if to as usize == around.number || !view.homes {
                continue;
            }
            for t in 0..TRADES {
                let own = t == FARMING || view.open[t];
                offers.pay[slot * 8 + t] = if own { view.pay[t] } else { -view.pay[FARMING] };
            }
            offers.living[slot] = (view.food_price + view.firewood_price).max(1.0) / living_here;
            offers.one_living[slot] = 1.0 / offers.living[slot];
            offers.others[slot] = paid(&view.pay) / paid_here;
            offers.one_price[slot] = 1.0 / view.goods_price.max(1.0);
            let distance = around.map.distance(around.number, to as usize);
            offers.journey[slot] = (s.journey * distance).min(s.journey_most).round();
            offers.unknown[slot] = distance / (distance + s.half_unknown);
            offers.can[slot] = 1.0;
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

    for &number in &notes.asking_move {
        let p = people[number as usize];
        // (a couple asks once, for whichever of them comes first)
        if p.spouse != NOBODY && asking.requests.iter().any(|r| r.person == p.spouse) {
            continue;
        }
        let slot = (p.mind - MOVES) as usize;
        let home = &homes[p.home as usize];
        let journey = weighed.offers.journey[slot] as i64;
        if home.coins < journey * home.members as i64 {
            continue;
        }
        if p.spouse != NOBODY {
            let mut with = asking.members.iter().map(|m| &m.1);
            let spouse = with.find(|q| q.id == p.spouse).expect("couples live together");
            let words = Words::<f32>::of(std::slice::from_ref(spouse));
            let weighing = Weighing::of(&words, &notes.homes[p.home as usize], weighed, &place.usual, moment);
            let gain = weighing.gain_of_moving(slot as u32, &weighed.offers);
            if gain < -s.objects * weighing.threshold {
                // Talked out of it, for now. (Those who go forget their
                // urge, so the copy among the members needn't know.)
                let urge = &mut people[number as usize].urge;
                *urge = (*urge as f32 * s.urge_carried) as u16;
                answer.objected += 1;
                continue;
            }
        }
        let to = place.heard[slot];
        asking.requests.push(Request {
            person: p.id,
            spouse: p.spouse,
            from: p.home,
            home: *home,
            to,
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
        let mut parties: Vec<(&Request, Party)> = Vec::new();
        let mut all_go = Vec::new();
        for request in self.requests.iter().filter(|r| r.granted) {
            // If no grown person would be left at home, nobody is.
            let gone: u16 = parties.iter().filter(|(r, _)| r.from == request.from).map(|(r, _)| r.grown()).sum();
            all_go.push(request.home.grown == gone + request.grown());
            parties.push((request, Party::default()));
        }
        let mut numbers = Vec::new();
        for (number, p) in &self.members {
            let with = parties.iter().zip(&all_go).position(|((r, _), all)| {
                let theirs = |id: u32| id != NOBODY && (id == r.person || id == r.spouse);
                p.home == r.from && (*all || theirs(p.id) || (!is_grown(p) && (theirs(p.mother) || theirs(p.father))))
            });
            if let Some(with) = with {
                parties[with].1.people.push(*p);
                numbers.push(*number);
            }
        }
        for i in 0..parties.len() {
            let (earlier, rest) = parties.split_at_mut(i);
            let (request, party) = &mut rest[0];
            let mut left = request.home;
            earlier.iter().filter(|(r, _)| r.from == request.from).for_each(|(_, party)| party.take_from(&mut left));
            let (n, of) = (party.people.len() as i64, left.members as i64);
            let share = |x: i64| x * n / of;
            party.coins = share(left.coins);
            party.food = share(left.food as i64) as u32;
            party.goods = share(left.goods as i64) as u32;
            // (Another who goes may leave them a farthing short.)
            party.journey = (request.journey * n).min(party.coins);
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
    fn take_from(&self, home: &mut Home) {
        home.members -= self.people.len() as u16;
        home.coins -= self.coins;
        home.food -= self.food;
        home.goods -= self.goods;
    }
}

/// `Person::mind` for the first of the places heard of.
pub(crate) const MOVES: u8 = TRADES as u8 + 1;

/// Homes are promised, place by place, to whoever luck puts first. Those who
/// get none stay where they are, and may ask again. Those who do are expected
/// where they are going.
pub(crate) fn promise_homes(places: &mut [Place], conditions: &[Conditions], answers: &[Answer], moment: &Moment) {
    let mut queue: Vec<(u32, u32, u32, u32)> = Vec::new();
    for (from, place) in places.iter().enumerate() {
        queue.extend(place.asking.requests.iter().enumerate().map(|(i, r)| {
            let turn = (moment.luck.draw(r.person, Ask::Turn, 1) * (1 << 24) as f32) as u32;
            (r.to, turn, from as u32, i as u32)
        }));
    }
    queue.sort_unstable();
    let (mut place, mut room) = (u32::MAX, 0);
    for &(to, _, from, i) in &queue {
        if to != place {
            place = to;
            // (a home may be made for each, so there must be numbers for them)
            let numbers = MOST_HOMES - places[to as usize].homes.len();
            let homes = conditions[to as usize].homes - answers[to as usize].new_homes;
            room = (homes as usize).min(numbers);
        }
        if room > 0 {
            room -= 1;
            places[from as usize].asking.requests[i as usize].granted = true;
        }
    }
    for from in 0..places.len() {
        if places[from].asking.requests.is_empty() {
            continue;
        }
        let asking = std::mem::take(&mut places[from].asking);
        for (request, party) in asking.going(moment.quarter, moment.settings).0 {
            let there = &mut places[request.to as usize];
            there.wives += party.people.iter().filter(|p| p.female && p.spouse != NOBODY).count() as u32;
            there.households += 1;
            there.expected.push(party);
        }
        places[from].asking = asking;
    }
}

/// As a quarter begins, those with a home to go to leave, and those expected
/// move in. Newcomers keep their trade if there is an opening in it, and farm
/// if not: gives the openings left.
pub(crate) fn come_and_go(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    answer: &mut Answer,
) -> [u32; TRADES] {
    let mut openings = conditions.openings;
    let asking = std::mem::take(&mut place.asking);
    let (parties, numbers) = asking.going(moment.quarter - 1, moment.settings);
    let expected = std::mem::take(&mut place.expected);
    if parties.is_empty() && expected.is_empty() {
        place.asking = asking;
        return openings;
    }

    for (request, party) in &parties {
        party.take_from(&mut place.homes[request.from as usize]);
        answer.went += party.people.len() as u32;
        answer.journeys += party.journey;
        answer.took_along += party.coins - party.journey;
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
        let home = Home { coins, food: party.food, goods: party.goods, members, ..Home::default() };
        let number = if empty < place.homes.len() { empty as u16 } else { place.add_home(Home::default()) };
        place.homes[number as usize] = home;
        answer.came += members as u32;
        answer.brought += coins;
        for mut p in party.people {
            (p.home, p.mind, p.urge, p.children, p.came) = (number, 0, 0, 0, moment.quarter as i16);
            // (school and master are left behind)
            p.busy = NOTHING;
            let trade = p.trade as usize;
            if trade != FARMING && p.age(moment.quarter) >= moment.settings.grown * 4 {
                match &mut openings[trade] {
                    0 => (p.trade, p.since) = (FARMING as u8, moment.quarter as i16),
                    open => *open -= 1,
                }
            }
            place.add_person(p);
        }
    }

    // People count the children who live in their place: those who left no
    // longer, and those who came from now on.
    let (stayed, came) = place.people.split_at_mut(staying);
    let gone: Vec<&Person> = parties.iter().flat_map(|(_, party)| &party.people).collect();
    let (kin_gone, kin_came) = (Kin::of(gone.iter().copied()), Kin::of(came.iter()));
    for p in stayed {
        if kin_gone.may_have(p) {
            p.children -= gone.iter().filter(|q| child_of(q, p)).count() as u8;
        }
        if kin_came.may_have(p) {
            came.iter_mut().for_each(|q| count_child(q, p));
        }
    }
    for i in 1..came.len() {
        let (earlier, p) = came.split_at_mut(i);
        earlier.iter_mut().for_each(|q| count_child(q, &mut p[0]));
    }
    openings
}

/// Tells at a glance of most people that they are neither parent nor child of
/// any of a few: under the last bits of a number, whether one whose number
/// ends so is among them, or has a child among them. (As when people die, see
/// `kin::deaths`.)
struct Kin([u8; Kin::MARKS]);

impl Kin {
    const MARKS: usize = 1024;
    const THERE: u8 = 1;
    const CHILD_THERE: u8 = 2;

    fn mark(id: u32) -> usize {
        id as usize % Kin::MARKS
    }

    fn of<'a>(few: impl Iterator<Item = &'a Person>) -> Kin {
        let mut marks = [0u8; Kin::MARKS];
        for p in few {
            marks[Kin::mark(p.id)] |= Kin::THERE;
            marks[Kin::mark(p.mother)] |= Kin::CHILD_THERE;
            marks[Kin::mark(p.father)] |= Kin::CHILD_THERE;
        }
        Kin(marks)
    }

    fn may_have(&self, p: &Person) -> bool {
        let parents = self.0[Kin::mark(p.mother)] | self.0[Kin::mark(p.father)];
        (parents & Kin::THERE) | (self.0[Kin::mark(p.id)] & Kin::CHILD_THERE) != 0
    }
}

fn child_of(child: &Person, p: &Person) -> bool {
    child.mother == p.id || child.father == p.id
}

/// If one of these two is the other's child, they count one more.
fn count_child(a: &mut Person, b: &mut Person) {
    b.children = b.children.saturating_add(child_of(a, b) as u8);
    a.children = a.children.saturating_add(child_of(b, a) as u8);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_the_nearest_and_stay_on_the_map() {
        let map = Map::new(23); // five across, the last row three long
        assert_eq!(map.near(12).take(4).collect::<Vec<_>>(), [11, 13, 7, 17]);
        assert_eq!(map.near(0).take(4).collect::<Vec<_>>(), [1, 5, 6, 2]);
        assert_eq!(map.near(22).take(3).collect::<Vec<_>>(), [21, 17, 16]);
        assert_eq!((map.distance(0, 1), map.distance(4, 5), map.distance(0, 18)), (1.0, 17f32.sqrt(), 18f32.sqrt()));
        assert_eq!(Map::new(1).near(0).count(), 0);
    }
}
