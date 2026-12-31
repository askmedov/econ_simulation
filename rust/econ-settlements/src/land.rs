//! What lies around a settlement: the kind of country, and what is in the
//! ground. It is laid out before anybody lives there, and people settle where
//! it feeds the most.
//!
//! Kinds of country and what is found in them are those of the older engine
//! (`econ-core`, laid out in `econ_sim/geography.py`), so that the two can be
//! joined one day.

use crate::industry::{Deposit, Industry};
use crate::reach::Map;
use crate::settings::Settings;
use econ_agents::luck::{Ask, Luck};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Terrain {
    /// Open farmland.
    #[default]
    Plain,
    /// The best fields, along a river.
    Valley,
    /// Poor fields, many sheep, and most of what is mined.
    Hills,
    Forest,
    /// Fewer fields, and fishing.
    Coast,
}

pub const TERRAINS: usize = 5;

impl Terrain {
    pub const ALL: [Terrain; TERRAINS] =
        [Terrain::Plain, Terrain::Valley, Terrain::Hills, Terrain::Forest, Terrain::Coast];

    pub fn name(self) -> &'static str {
        ["plain", "valley", "hills", "forest", "coast"][self as usize]
    }

    /// One mark for each, to draw a map with.
    pub fn mark(self) -> char {
        ['.', '=', '^', 'f', '~'][self as usize]
    }
}

/// What a kind of country gives a living to, as shares of the grown people who
/// settle in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Country {
    pub fields: f32,
    pub sheep: f32,
    pub fishing: f32,
    pub woods: f32,
    /// How large villages are in it, against those of the plain.
    pub size: f32,
}

/// Where a settlement lies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Site {
    pub terrain: Terrain,
    pub deposits: Vec<Deposit>,
    /// How good it is to settle in, against others.
    pub worth: f32,
}

/// What the draws of a site are for (all under `Ask::Founding`).
const WORTH: u32 = 2;
const RICHNESS: u32 = 16;
const SIZE: u32 = 32;
const FIELDS: u32 = 48;

/// Lays out the country: ranges of hills, forests, rivers from west to east, a
/// coast along the east, and what is in the ground.
pub(crate) fn lay_out(map: &Map, places: usize, luck: &Luck, s: &Settings) -> Vec<Site> {
    let mut sites = vec![Site::default(); places];
    let across = map.across();
    let field = |which: u32, patch: f32| -> Vec<f32> {
        (0..places).map(|place| smooth(place % across, place / across, patch, which, luck)).collect()
    };
    let (height, woods) = (field(0, s.range_across), field(1, s.range_across * 0.6));
    // (Of a small country, one row is a river's.)
    let rows = places.div_ceil(across);
    let rivers = ((rows as f32 / s.river_every).round() as usize).max(1);
    for river in 0..rivers {
        let draw = |which: u32| luck.draw(river as u32, Ask::Founding, FIELDS + 2 + which);
        let (bend, wide) = (draw(0) * std::f32::consts::TAU, 0.15 * rows as f32 / rivers as f32);
        for east in 0..across {
            let along = east as f32 / s.river_every * std::f32::consts::TAU / 1.5;
            let south = (river as f32 + 0.5) * rows as f32 / rivers as f32 + wide * (along + bend).sin();
            if let Some(site) = sites.get_mut(south as usize * across + east) {
                site.terrain = Terrain::Valley;
            }
        }
    }
    if s.coast {
        sites.iter_mut().skip(across - 1).step_by(across).for_each(|site| site.terrain = Terrain::Coast);
    }
    // (Hills and forests are drawn from what is left, so that a small country
    // has some of each.)
    for place in highest(&height, s.hills, |place| sites[place].terrain == Terrain::Plain) {
        sites[place].terrain = Terrain::Hills;
    }
    for place in highest(&woods, s.forest, |place| sites[place].terrain == Terrain::Plain) {
        sites[place].terrain = Terrain::Forest;
    }

    for industry in Industry::ALL {
        let Some(found) = &s.industry(industry).found else { continue };
        let which = industry as u32;
        let runs = field(8 + which, found.patch);
        let fits = |place: usize| found.terrains.contains(&sites[place].terrain);
        for place in highest(&runs, found.share, fits) {
            let draw = |of: u32| luck.draw(place as u32, Ask::Founding, of + which);
            sites[place].deposits.push(Deposit {
                industry,
                // (a few are much richer than most)
                rich: (1.0 - draw(RICHNESS)).max(1.0 / (found.richest * found.richest)).powf(-0.5),
                size: found.spread.powf(2.0 * draw(SIZE) - 1.0),
                dug: 0.0,
            });
        }
    }
    for (place, site) in sites.iter_mut().enumerate() {
        let luck = luck.draw(place as u32, Ask::Founding, WORTH);
        site.worth = s.country[site.terrain as usize].size * (0.2 + 1.6 * luck);
    }
    sites
}

/// The share of the places that fit where a field is highest, at least one if
/// any does.
fn highest(field: &[f32], share: f32, fits: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut places: Vec<usize> = (0..field.len()).filter(|&place| fits(place)).collect();
    if share <= 0.0 || places.is_empty() {
        return Vec::new();
    }
    places.sort_by(|&a, &b| field[b].total_cmp(&field[a]).then(a.cmp(&b)));
    places.truncate(((places.len() as f32 * share).round() as usize).max(1));
    places
}

/// A field that changes smoothly, in patches so many steps across.
fn smooth(east: usize, south: usize, patch: f32, which: u32, luck: &Luck) -> f32 {
    let at = |x: usize, y: usize| luck.draw((x + y * 4096) as u32, Ask::Founding, FIELDS + 16 + which);
    let split = |x: usize| {
        let x = x as f32 / patch;
        let part = x.fract();
        (x as usize, part * part * (3.0 - 2.0 * part))
    };
    let ((x, east), (y, south)) = (split(east), split(south));
    let between = |a: f32, b: f32, part: f32| a + (b - a) * part;
    between(between(at(x, y), at(x + 1, y), east), between(at(x, y + 1), at(x + 1, y + 1), east), south)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_country_has_all_kinds_of_land_and_what_is_mined_lies_where_it_can() {
        let s = Settings::default();
        for places in [40, 200, 2000] {
            let map = Map::new(places);
            let sites = lay_out(&map, places, &Luck::new(places as u64, 0), &s);
            let count = |t: Terrain| sites.iter().filter(|x| x.terrain == t).count();
            assert!(Terrain::ALL.iter().all(|&t| count(t) > 0), "{places} places");
            assert!((0.1..0.25).contains(&(count(Terrain::Hills) as f32 / places as f32)));
            for industry in Industry::ALL {
                let with: Vec<&Site> =
                    sites.iter().filter(|x| x.deposits.iter().any(|d| d.industry == industry)).collect();
                match &s.industry(industry).found {
                    Some(found) => {
                        assert!(!with.is_empty(), "no {} in {places} places", industry.name());
                        assert!(with.iter().all(|x| found.terrains.contains(&x.terrain)));
                    }
                    None => assert!(with.is_empty()),
                }
            }
        }
    }

    #[test]
    fn neighbours_have_much_the_same_country() {
        let luck = Luck::new(1, 0);
        let near: f32 = (0..500).map(|x| (smooth(x, 7, 12.0, 0, &luck) - smooth(x + 1, 7, 12.0, 0, &luck)).abs()).sum();
        let far: f32 = (0..500).map(|x| (smooth(x, 7, 12.0, 0, &luck) - smooth(x + 40, 7, 12.0, 0, &luck)).abs()).sum();
        assert!(near < 0.25 * far, "{near} next door, {far} far away");
    }
}
