//! Who trades where: each place at the market nearest to it, each market town
//! with the city nearest to it.

use std::ops::Range;

/// Where places lie: row by row on a square map, one step from each other.
/// (The agents reckon their journeys on the same one, `econ_agents::moving`.
/// It is theirs alone, so it is drawn again here.)
#[derive(Clone, Copy, Debug)]
pub struct Map {
    places: usize,
    across: usize,
}

/// Nowhere: a place with no market to go to.
pub const NOWHERE: u32 = u32::MAX;

impl Map {
    pub fn new(places: usize) -> Map {
        Map { places, across: ((places as f64).sqrt().ceil() as usize).max(1) }
    }

    pub fn places(&self) -> usize {
        self.places
    }

    /// How many places lie in a row.
    pub fn across(&self) -> usize {
        self.across
    }

    pub fn distance(&self, a: usize, b: usize) -> f32 {
        let apart = |a: usize, b: usize| a.abs_diff(b) as f32;
        let (east, south) = (apart(a % self.across, b % self.across), apart(a / self.across, b / self.across));
        (east * east + south * south).sqrt()
    }

    /// How far each place of a part of a row is from another.
    fn distances(&self, row: Range<usize>, to: usize) -> impl Iterator<Item = (usize, f32)> {
        let (x, y) = (to % self.across, to / self.across);
        let (first, south) = (row.start % self.across, (row.start / self.across).abs_diff(y) as f32);
        row.enumerate().map(move |(k, from)| {
            let east = (first + k).abs_diff(x) as f32;
            (from, (east * east + south * south).sqrt())
        })
    }

    /// Calls `each` with every place exactly `ring` columns or rows away (not
    /// both more), and its distance.
    fn ring(&self, from: usize, ring: usize, mut each: impl FnMut(usize, f32)) {
        let (x, y) = ((from % self.across) as isize, (from / self.across) as isize);
        let ring = ring as isize;
        let mut at = |east: isize, south: isize| {
            let (x, y) = (x + east, y + south);
            let to = y * self.across as isize + x;
            if (0..self.across as isize).contains(&x) && y >= 0 && to < self.places as isize {
                each(to as usize, ((east * east + south * south) as f32).sqrt());
            }
        };
        if ring == 0 {
            return at(0, 0);
        }
        for along in -ring..=ring {
            at(along, -ring);
            at(along, ring);
        }
        for along in 1 - ring..ring {
            at(-ring, along);
            at(ring, along);
        }
    }

    /// The nearest place that is one of `these` (of several as near, the one
    /// with the lowest number), and how far it is.
    pub fn nearest(&self, from: usize, these: impl Fn(usize) -> bool) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for ring in 0..=self.across {
            // (nothing in this ring or beyond is nearer than `ring`)
            if best.is_some_and(|(_, near)| near < ring as f32) {
                break;
            }
            self.ring(from, ring, |to, far| {
                if best.is_none_or(|(b, near)| (far, to) < (near, b)) && these(to) {
                    best = Some((to, far));
                }
            });
        }
        best
    }

    /// Calls `each` with every place nearer to `from` than `reach` (the
    /// distance of some place, or infinite), a part of a row at a time.
    fn within(&self, from: usize, reach: f32, mut each: impl FnMut(Range<usize>)) {
        let (x, y) = (from % self.across, from / self.across);
        // (squares of distances are whole numbers)
        let square = if reach.is_finite() { (reach * reach).round() as usize } else { usize::MAX };
        let rows = self.places.div_ceil(self.across);
        let mut wide = self.across;
        for south in (0..rows).take_while(|south| south * south < square) {
            while wide * wide + south * south >= square {
                wide -= 1;
            }
            let row = |y: usize| {
                let first = y * self.across;
                let end = (first + (x + wide + 1).min(self.across)).min(self.places);
                (first + x.saturating_sub(wide)).min(end)..end
            };
            if south <= y {
                each(row(y - south));
            }
            if south > 0 && y + south < rows {
                each(row(y + south));
            }
        }
    }
}

/// The market each place goes to, and how far it is.
#[derive(Clone, Debug, Default)]
pub struct Areas {
    pub market: Vec<u32>,
    pub far: Vec<f32>,
    /// By place: the people whose market it is (0 if it has none).
    pub custom: Vec<f32>,
}

impl Areas {
    /// Where the `people` of each place trade, if these places have a market.
    pub fn of(map: &Map, people: &[u32], has_market: &[bool]) -> Areas {
        let n = people.len();
        let mut areas = Areas { market: vec![NOWHERE; n], far: vec![0.0; n], custom: vec![0.0; n] };
        if !has_market.contains(&true) {
            return areas;
        }
        for (place, &living) in people.iter().enumerate() {
            let (market, far) = map.nearest(place, |to| has_market[to]).expect("there is a market");
            (areas.market[place], areas.far[place]) = (market as u32, far);
            areas.custom[market] += living as f32;
        }
        areas
    }

    /// How many people would come to a market at each place, if it had one:
    /// those with none, or a farther one.
    fn would_come(&self, map: &Map, people: &[u32]) -> Vec<f32> {
        let mut come = vec![0.0; people.len()];
        for (place, &living) in people.iter().enumerate().filter(|(_, living)| **living > 0) {
            let reach = if self.market[place] == NOWHERE { f32::INFINITY } else { self.far[place] };
            map.within(place, reach, |row| come[row].iter_mut().for_each(|come| *come += living as f32));
        }
        come
    }
}

/// Where new markets do well: `opens` people or more would come, and those that
/// lose people to it are left with as many. (Those with fewer than `keeps` are
/// given up anyway.) So the law had it around 1300: a new market mustn't harm
/// another nearby. The best come first. `areas` is brought up to date.
pub fn new_markets(
    map: &Map,
    people: &[u32],
    areas: &mut Areas,
    (opens, keeps): (f32, f32),
    may: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let come = areas.would_come(map, people);
    // (With others opened first, only fewer would come.)
    let mut chances: Vec<usize> = (0..people.len()).filter(|&place| come[place] >= opens && may(place)).collect();
    chances.sort_by(|&a, &b| come[b].total_cmp(&come[a]).then(a.cmp(&b)));
    let nobody_goes = areas.market.contains(&NOWHERE);
    let farthest = if nobody_goes { f32::INFINITY } else { areas.far.iter().copied().fold(0.0, f32::max) };
    let (mut new, mut nearer, mut lost) = (Vec::new(), Vec::new(), Vec::<(u32, f32)>::new());
    for place in chances {
        nearer.clear();
        lost.clear();
        map.within(place, farthest, |row| {
            for (from, far) in map.distances(row, place) {
                let market = areas.market[from];
                if market == NOWHERE || far < areas.far[from] {
                    nearer.push(from);
                    match lost.iter_mut().find(|(m, _)| *m == market) {
                        Some((_, lost)) => *lost += people[from] as f32,
                        None => lost.push((market, people[from] as f32)),
                    }
                }
            }
        });
        let comes: f32 = lost.iter().map(|(_, lost)| lost).sum();
        let harms = |&(market, lost): &(u32, f32)| {
            let has = areas.custom.get(market as usize).copied().unwrap_or(0.0);
            has >= keeps && has - lost < opens
        };
        if comes < opens || lost.iter().any(harms) {
            continue;
        }
        for &from in &nearer {
            if let Some(custom) = areas.custom.get_mut(areas.market[from] as usize) {
                *custom -= people[from] as f32;
            }
            (areas.market[from], areas.far[from]) = (place as u32, map.distance(from, place));
        }
        areas.custom[place] = comes;
        new.push(place);
    }
    new
}

/// The market towns others look to for what is made nowhere else.
#[derive(Clone, Debug, Default)]
pub struct Cities {
    pub cities: Vec<u32>,
    /// By place: the people who look to it.
    pub custom: Vec<f32>,
}

impl Cities {
    /// Goes over them again as markets and people have changed. Those with fewer
    /// than `keeps` are no longer looked to. At most one more a year becomes a
    /// city, of those that `may`, where `opens` people or more would be nearer
    /// to it and those that lose people to it are left with as many. There is
    /// always one, if there is any market.
    pub fn renew(&mut self, map: &Map, areas: &Areas, (opens, keeps): (f32, f32), may: impl Fn(usize) -> bool) {
        let markets: Vec<usize> = (0..areas.custom.len()).filter(|&place| areas.custom[place] > 0.0).collect();
        self.cities.retain(|&city| areas.custom[city as usize] > 0.0);
        self.custom = self.share_out(map, areas, &markets);
        if self.cities.len() > 1 {
            let least = |&city: &u32| self.custom[city as usize];
            let smallest = self.cities.iter().copied().min_by(|a, b| least(a).total_cmp(&least(b)));
            if let Some(smallest) = smallest.filter(|city| least(city) < keeps) {
                self.cities.retain(|&city| city != smallest);
                self.custom = self.share_out(map, areas, &markets);
            }
        }
        let far: Vec<f32> =
            markets.iter().map(|&m| self.look_to(map, m).map_or(f32::INFINITY, |(_, far)| far)).collect();
        let would_look = |to: usize| -> f32 {
            let nearer = markets.iter().zip(&far).filter(|(&m, &far)| map.distance(m, to) < far);
            nearer.map(|(&m, _)| areas.custom[m]).sum()
        };
        // (the first is the town with the most custom of its own)
        let mut chances: Vec<(f32, usize)> = markets.iter().map(|&m| (would_look(m), m)).collect();
        chances.retain(|&(come, place)| self.cities.is_empty() || (come >= opens && may(place)));
        chances.sort_by(|a, b| {
            let own = |m: usize| areas.custom[m];
            b.0.total_cmp(&a.0).then(own(b.1).total_cmp(&own(a.1))).then(a.1.cmp(&b.1))
        });
        for (_, place) in chances {
            self.cities.push(place as u32);
            let custom = self.share_out(map, areas, &markets);
            // (A well-placed upstart doesn't unseat a city that has long stood.)
            let left_enough = |city: usize| custom[city] >= opens || custom[city] == self.custom[city];
            if self.cities.len() == 1 || self.cities.iter().all(|&city| left_enough(city as usize)) {
                self.custom = custom;
                return;
            }
            self.cities.pop();
        }
    }

    /// The city the people of a market town look to, and how far it is.
    pub fn look_to(&self, map: &Map, market: usize) -> Option<(u32, f32)> {
        let far = self.cities.iter().map(|&city| (city, map.distance(market, city as usize)));
        far.min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
    }

    fn share_out(&self, map: &Map, areas: &Areas, markets: &[usize]) -> Vec<f32> {
        let mut custom = vec![0.0; areas.custom.len()];
        for &market in markets {
            if let Some((city, _)) = self.look_to(map, market) {
                custom[city as usize] += areas.custom[market];
            }
        }
        custom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_goes_to_the_nearest_market() {
        let map = Map::new(100);
        let people = vec![10; 100];
        let markets: Vec<bool> = (0..100).map(|p| p == 11 || p == 77).collect();
        let areas = Areas::of(&map, &people, &markets);
        for place in 0..100 {
            let near = [11, 77].into_iter().min_by(|&a, &b| map.distance(place, a).total_cmp(&map.distance(place, b)));
            assert_eq!(areas.market[place] as usize, near.unwrap(), "place {place}");
            assert_eq!(areas.far[place], map.distance(place, areas.market[place] as usize));
        }
        assert_eq!(areas.custom[11] + areas.custom[77], 1000.0);
        assert_eq!(Areas::of(&map, &people, &[false; 100]).market[5], NOWHERE);
    }

    #[test]
    fn all_within_reach_are_found_and_no_others() {
        for places in [1, 7, 90, 100] {
            let map = Map::new(places);
            for from in 0..places {
                let far = (0..places).map(|to| map.distance(from, to)).chain([f32::INFINITY]);
                for reach in far {
                    let mut found = Vec::new();
                    map.within(from, reach, |row| {
                        map.distances(row.clone(), from).for_each(|(to, far)| assert_eq!(far, map.distance(to, from)));
                        found.extend(row);
                    });
                    found.sort_unstable();
                    let near: Vec<usize> = (0..places).filter(|&to| map.distance(from, to) < reach).collect();
                    assert_eq!(found, near, "nearer to {from} than {reach}, of {places}");
                }
            }
        }
    }

    #[test]
    fn a_new_market_opens_where_enough_come_and_none_is_ruined() {
        let map = Map::new(400);
        let people: Vec<u32> = (0..400).map(|p| 300 + p * 7 % 130).collect();
        let mut markets = vec![false; 400];
        for opens in [10_000.0, 20_000.0] {
            markets.fill(false);
            markets[0] = true;
            let mut areas = Areas::of(&map, &people, &markets);
            let new = new_markets(&map, &people, &mut areas, (opens, 4000.0), |place| place % 2 == 1);
            assert!(new.len() > 2, "{new:?}");
            for &place in &new {
                assert_eq!(place % 2, 1);
                markets[place] = true;
            }
            // Their areas are what they would be had they always been there,
            // but for who goes where of two as near.
            let anew = Areas::of(&map, &people, &markets);
            assert_eq!(areas.far, anew.far);
            for place in (0..400).filter(|&place| markets[place]) {
                let custom = areas.custom[place];
                assert!(custom >= opens, "{custom} come to place {place}");
                let goes = (0..400).filter(|&p| areas.market[p] as usize == place).map(|p| people[p]).sum::<u32>();
                assert_eq!(custom, goes as f32);
            }
            // There is no room for another.
            assert_eq!(new_markets(&map, &people, &mut areas, (opens, 4000.0), |place| place % 2 == 1), []);
        }
        // Without any market everybody would come to the first.
        let mut none = Areas::of(&map, &people, &[false; 400]);
        assert_eq!(new_markets(&map, &people, &mut none, (1.0, f32::INFINITY), |_| true)[0], 0);
    }

    #[test]
    fn there_is_always_a_city_and_a_second_only_where_enough_would_look_to_it() {
        let map = Map::new(400);
        let people = vec![500; 400];
        let markets: Vec<bool> = (0..400).map(|p| p % 20 % 5 == 2 && p / 20 % 5 == 2).collect();
        let areas = Areas::of(&map, &people, &markets);
        let mut cities = Cities::default();
        cities.renew(&map, &areas, (1e9, 0.0), |_| true);
        assert_eq!(cities.cities.len(), 1);
        cities.renew(&map, &areas, (1e9, 0.0), |_| true);
        assert_eq!(cities.cities.len(), 1, "too few would look to a second");
        cities.renew(&map, &areas, (60_000.0, 0.0), |_| false);
        assert_eq!(cities.cities.len(), 1, "no other is large enough");
        cities.renew(&map, &areas, (60_000.0, 0.0), |_| true);
        assert_eq!(cities.cities.len(), 2);
        assert_eq!(cities.custom.iter().sum::<f32>(), 200_000.0);
        cities.renew(&map, &areas, (1e9, 150_000.0), |_| true);
        assert_eq!(cities.cities.len(), 1, "one had too few");
        let stands = cities.cities.clone();
        cities.renew(&map, &areas, (101_000.0, 0.0), |_| true);
        assert_eq!(cities.cities, stands, "a second would have left it too few");
    }
}
