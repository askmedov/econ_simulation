//! One person.

use crate::lanes::{Lanes, MOST};
use crate::settings::OLDEST;

/// Farming, woodcutting, crafts, healing, teaching.
pub const TRADES: usize = 8;
pub const FARMING: usize = 0;
pub const WOODCUTTING: usize = 1;
pub const HEALING: usize = 3;
pub const TEACHING: usize = 4;
/// These three are there only where somebody hands in pay and openings for them.
/// (Until then craftsmen do their work.)
pub const BUILDING: usize = 5;
pub const INNKEEPING: usize = 6;
pub const GUARDING: usize = 7;
pub const TRADE_NAMES: [&str; TRADES] =
    ["farming", "woodcutting", "crafts", "healing", "teaching", "building", "innkeeping", "guarding"];

/// What somebody is busy with, besides working and resting: nothing, going to
/// school, or (a child) learning a trade from a master.
pub const NOTHING: u8 = 0;
pub const STUDYING: u8 = 1;
pub const APPRENTICED: u8 = 2;

/// What somebody does for their place besides their trade (`Person::office`).
/// Whoever runs the place gives an office to a grown person, or takes it back,
/// between quarters: here nobody does.
pub const OFFICES: usize = 5;
pub const NO_OFFICE: u8 = 0;
pub const COUNCIL: u8 = 1;
pub const GUARD: u8 = 2;
pub const CAPTAIN: u8 = 3;
pub const RULER: u8 = 4;

/// Nobody: no spouse, or a mother or father not known here.
pub const NOBODY: u32 = 0;

/// How finely shares from 0 to 1 are kept: in 255ths or in 65,535ths.
pub const FINE: f32 = 65535.0;
pub const COARSE: f32 = 255.0;
/// How finely an urge is kept, and what a person would keep.
pub const URGE: f32 = 8192.0;
pub const KEEPS: f32 = 10.0;

/// A person, in 64 bytes: what a processor fetches from memory at once.
///
/// The first half seldom changes, the second does every quarter. Rules read
/// it in words of four bytes, several people at once (`Words`), so what is
/// moved here must be moved there.
///
/// Dates are in quarters since the start, before it if negative: a date
/// needn't be rewritten every quarter, as an age would.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C, align(64))]
pub struct Person {
    pub id: u32,
    pub mother: u32,
    pub father: u32,
    pub spouse: u32,
    pub born: i16,
    /// When they took up their trade. (A child's: when it will, unless it is
    /// apprenticed.)
    pub since: i16,
    /// Their home, by its number in their place.
    pub home: u16,
    /// Their trade. For a child the one it is apprenticed in, or else that of
    /// its mother or father, where it helps.
    pub trade: u8,
    /// Quarters taught.
    pub schooling: u8,
    pub female: bool,
    pub reads: bool,
    // Traits, 0 to 1 in 255ths.
    /// How soon they make up their mind.
    pub decisiveness: u8,
    /// How much risk weighs with them.
    pub caution: u8,
    /// How far ahead they look.
    pub patience: u8,
    pub thrift: u8,
    /// To their place.
    pub attachment: u8,
    pub ambition: u8,

    /// 0 to 1, in 65,535ths.
    pub health: u16,
    /// How satisfied they are, in 65,535ths. Worked out each quarter from its
    /// parts (in 255ths; health is a part too), never set.
    pub satisfaction: u16,
    /// What they are used to, by part of satisfaction, in 65,535ths.
    pub used_security: u16,
    pub used_family: u16,
    pub used_standing: u16,
    /// How strong the urge to make the change on their mind is, in 8,192ths
    /// of a point of satisfaction.
    pub urge: u16,
    pub provided: u8,
    pub security: u8,
    pub family: u8,
    pub standing: u8,
    /// For those who died lately, in 255ths; it fades.
    pub grief: u8,
    /// Children living in their place.
    pub children: u8,
    /// The change on their mind: 0 for none, 1 and on for a trade, and after
    /// those for a place, by where it stands among those heard of.
    pub mind: u8,
    /// How many quarters' living they would have their home keep in coins, in
    /// tenths.
    pub keeps: u8,
    /// Farthings they were paid this quarter, after the levy.
    pub earned: u16,
    /// When they came to their place. (For those born there, when they were
    /// born.)
    pub came: i16,
    /// How strong a single person's wish to marry is, as `urge`.
    pub wish: u16,
    pub used_rest: u16,
    /// The share of their days they rest, in 255ths.
    pub rests: u8,
    /// `NOTHING`, `STUDYING` or `APPRENTICED`.
    pub busy: u8,
    /// `NO_OFFICE`, `COUNCIL`, `GUARD`, `CAPTAIN` or `RULER`. It ends when they
    /// die or move away (`Answer::left_office`).
    pub office: u8,
    /// How they feel about being governed, in 255ths: 0 is no grievance. It
    /// stands beside satisfaction and is no part of it.
    pub grievance: u8,
}

const _: () = assert!(std::mem::size_of::<Person>() == 64);
const _: () = assert!(std::mem::offset_of!(Person, health) == 32);
#[cfg(target_endian = "big")]
compile_error!("people are read in words, whose first byte must be the lowest");

/// Half a person, in words.
pub(crate) type Half = [u32; 8];

/// Several people's records, a word at a time, taken apart by name.
pub(crate) struct Words<L: Lanes> {
    first: [L::Whole; 8],
    pub second: [L::Whole; 8],
}

impl<L: Lanes> Words<L> {
    /// Up to `L::N` people. Any missing count as not yet born, in the first
    /// home.
    #[inline(always)]
    pub fn of(people: &[Person]) -> Words<L> {
        const NOT_YET: u32 = 0x7FFF_7FFF;
        const MISSING: [Half; 2] = [[0, 0, 0, 0, NOT_YET, 0, 0, 0], [0; 8]];
        let halves: [&[Half; 2]; MOST] = std::array::from_fn(|k| people.get(k).map_or(&MISSING, Person::halves));
        Words { first: L::turn_round(halves.map(|h| &h[0])), second: L::turn_round(halves.map(|h| &h[1])) }
    }

    #[inline(always)]
    pub fn id(&self) -> L::Whole {
        self.first[0]
    }
    #[inline(always)]
    pub fn spouse(&self) -> L::Whole {
        self.first[3]
    }
    /// Age in quarters, and quarters in their trade (less than 0 if they have none yet).
    #[inline(always)]
    pub fn age(&self, quarter: i32) -> L::Whole {
        L::minus(L::whole(quarter as u32), L::low_signed(self.first[4]))
    }
    /// Age in years, up to the oldest that tables tell apart. (The newborn are
    /// a quarter short of 0 until the next begins.)
    #[inline(always)]
    pub fn years(&self, quarter: i32) -> L::Whole {
        L::shift_right::<2>(L::clip(self.age(quarter), 0, OLDEST as i32 * 4))
    }
    #[inline(always)]
    pub fn practice(&self, quarter: i32) -> L {
        L::from_whole(L::minus(L::whole(quarter as u32), L::high_signed(self.first[4])))
    }
    #[inline(always)]
    pub fn earned(&self) -> L {
        L::from_whole(L::part::<0>(self.second[5], 0xFFFF))
    }
    /// Quarters they have lived in their place.
    #[inline(always)]
    pub fn stayed(&self, quarter: i32) -> L {
        L::from_whole(L::minus(L::whole(quarter as u32), L::high_signed(self.second[5])))
    }
    #[inline(always)]
    pub fn trade(&self) -> L::Whole {
        L::part::<16>(self.first[5], 0xFF)
    }
    /// Years taught.
    #[inline(always)]
    pub fn schooling(&self) -> L {
        L::from_whole(L::part::<24>(self.first[5], 0xFF)) * L::all(0.25)
    }
    #[inline(always)]
    pub fn female(&self) -> L::Whole {
        L::part::<0>(self.first[6], 0xFF)
    }
    #[inline(always)]
    pub fn reads(&self) -> L::Whole {
        L::part::<8>(self.first[6], 0xFF)
    }
    #[inline(always)]
    pub fn decisiveness(&self) -> L::Whole {
        L::part::<16>(self.first[6], 0xFF)
    }
    #[inline(always)]
    pub fn caution(&self) -> L {
        share_of_255(L::part::<24>(self.first[6], 0xFF))
    }
    #[inline(always)]
    pub fn patience(&self) -> L {
        share_of_255(L::part::<0>(self.first[7], 0xFF))
    }
    #[inline(always)]
    pub fn thrift(&self) -> L {
        share_of_255(L::part::<8>(self.first[7], 0xFF))
    }
    #[inline(always)]
    pub fn attachment(&self) -> L {
        share_of_255(L::part::<16>(self.first[7], 0xFF))
    }
    #[inline(always)]
    pub fn ambition(&self) -> L {
        share_of_255(L::part::<24>(self.first[7], 0xFF))
    }
    #[inline(always)]
    pub fn health(&self) -> L {
        share_of_65535(L::part::<0>(self.second[0], 0xFFFF))
    }
    /// Security, family, standing and rest they are used to.
    #[inline(always)]
    pub fn used(&self) -> [L; 4] {
        [
            share_of_65535(L::part::<0>(self.second[1], 0xFFFF)),
            share_of_65535(L::part::<16>(self.second[1], 0xFFFF)),
            share_of_65535(L::part::<0>(self.second[2], 0xFFFF)),
            share_of_65535(L::part::<16>(self.second[6], 0xFFFF)),
        ]
    }
    #[inline(always)]
    pub fn urge(&self) -> L {
        L::from_whole(L::part::<16>(self.second[2], 0xFFFF)) * L::all(1.0 / URGE)
    }
    #[inline(always)]
    pub fn wish(&self) -> L {
        L::from_whole(L::part::<0>(self.second[6], 0xFFFF)) * L::all(1.0 / URGE)
    }
    #[inline(always)]
    pub fn rests(&self) -> L {
        share_of_255(L::part::<0>(self.second[7], 0xFF))
    }
    #[inline(always)]
    pub fn busy(&self) -> L::Whole {
        L::part::<8>(self.second[7], 0xFF)
    }
    #[inline(always)]
    pub fn office(&self) -> L::Whole {
        L::part::<16>(self.second[7], 0xFF)
    }
    #[inline(always)]
    pub fn grievance(&self) -> L {
        share_of_255(L::shift_right::<24>(self.second[7]))
    }
    #[inline(always)]
    pub fn family(&self) -> L {
        share_of_255(L::part::<16>(self.second[3], 0xFF))
    }
    #[inline(always)]
    pub fn grief(&self) -> L {
        share_of_255(L::part::<0>(self.second[4], 0xFF))
    }
    #[inline(always)]
    pub fn children(&self) -> L {
        L::from_whole(L::part::<8>(self.second[4], 0xFF))
    }
    #[inline(always)]
    pub fn mind(&self) -> L {
        L::from_whole(L::part::<16>(self.second[4], 0xFF))
    }
    #[inline(always)]
    pub fn keeps(&self) -> L {
        L::from_whole(L::part::<24>(self.second[4], 0xFF)) * L::all(1.0 / KEEPS)
    }

    // Written back, each to the nearest step in which it is kept.
    #[inline(always)]
    pub fn set_health_and_satisfaction(&mut self, health: L::Whole, satisfaction: L::Whole) {
        self.second[0] = L::or(health, L::shift_left::<16>(satisfaction));
    }
    #[inline(always)]
    pub fn set_used(&mut self, used: [L; 4]) {
        let [security, family, standing, rest] = used.map(|u| (u * L::all(FINE)).to_whole());
        self.second[1] = L::or(security, L::shift_left::<16>(family));
        self.second[2] = L::or(standing, L::and(self.second[2], 0xFFFF_0000));
        self.second[6] = L::or(L::and(self.second[6], 0xFFFF), L::shift_left::<16>(rest));
    }
    #[inline(always)]
    pub fn set_urge(&mut self, urge: L) {
        let urge = (urge * L::all(URGE)).to_whole();
        self.second[2] = L::or(L::and(self.second[2], 0xFFFF), L::shift_left::<16>(urge));
    }
    /// Food and warmth, security, family and standing, in 255ths.
    #[inline(always)]
    pub fn set_parts(&mut self, parts: [L::Whole; 4]) {
        let [provided, security, family, standing] = parts;
        self.second[3] = L::or(
            L::or(provided, L::shift_left::<8>(security)),
            L::or(L::shift_left::<16>(family), L::shift_left::<24>(standing)),
        );
    }
    #[inline(always)]
    pub fn set_grief(&mut self, grief: L::Whole) {
        self.second[4] = L::or(grief, L::and(self.second[4], 0xFFFF_FF00));
    }
    #[inline(always)]
    pub fn set_mind_and_keeps(&mut self, mind: L, keeps: L) {
        let keeps = (keeps * L::all(KEEPS)).to_whole();
        self.second[4] = L::or(
            L::and(self.second[4], 0xFFFF),
            L::or(L::shift_left::<16>(mind.to_whole()), L::shift_left::<24>(keeps)),
        );
    }

    #[inline(always)]
    pub fn set_grievance(&mut self, grievance: L::Whole) {
        self.second[7] = L::or(L::and(self.second[7], 0x00FF_FFFF), L::shift_left::<24>(grievance));
    }
    #[inline(always)]
    pub fn set_rests(&mut self, rests: L) {
        let rests = (rests * L::all(COARSE)).to_whole();
        self.second[7] = L::or(L::and(self.second[7], 0xFFFF_FF00), rests);
    }

    /// Puts the second half of their records back.
    #[inline(always)]
    pub fn put_back(self, people: &mut [Person]) {
        if people.len() == MOST {
            let mut people = people.iter_mut();
            L::turn_back(self.second, std::array::from_fn(|_| people.next().expect("there are as many").second_half()));
        } else {
            let mut halves = [[0; 8]; MOST];
            L::turn_back(self.second, halves.each_mut());
            for (p, half) in people.iter_mut().zip(halves) {
                *p.second_half() = half;
            }
        }
    }
}

#[inline(always)]
fn share_of_255<L: Lanes>(x: L::Whole) -> L {
    L::from_whole(x) * L::all(1.0 / COARSE)
}

#[inline(always)]
fn share_of_65535<L: Lanes>(x: L::Whole) -> L {
    L::from_whole(x) * L::all(1.0 / FINE)
}

impl Person {
    #[inline(always)]
    fn halves(&self) -> &[Half; 2] {
        // Sound: the record is 64 bytes in a fixed order with none unused, and
        // any bytes make words.
        unsafe { &*(self as *const Person).cast() }
    }

    /// The half that changes.
    #[inline(always)]
    fn second_half(&mut self) -> &mut Half {
        // Sound: as above; and any words make a second half, since it holds
        // nothing but whole numbers.
        unsafe { &mut (*(self as *mut Person).cast::<[Half; 2]>())[1] }
    }

    /// Age in quarters.
    #[inline(always)]
    pub fn age(&self, quarter: i32) -> i32 {
        quarter - self.born as i32
    }

    pub fn years(&self, quarter: i32) -> i32 {
        self.age(quarter) / 4
    }

    /// How far they have had enough, from 0 to 1: governed badly, hungry, or
    /// less secure or looked up to than they are used to.
    pub fn had_enough(&self) -> f32 {
        let (coarse, fine) = (|x: u8| x as f32 / 255.0, |x: u16| x as f32 / 65535.0);
        let fallen = (fine(self.used_security) - coarse(self.security)).max(0.0)
            + (fine(self.used_standing) - coarse(self.standing)).max(0.0);
        (coarse(self.grievance) + 1.0 - coarse(self.provided) + 0.5 * fallen).min(1.0)
    }

    pub fn traits(&self) -> [u8; 6] {
        [self.decisiveness, self.caution, self.patience, self.thrift, self.attachment, self.ambition]
    }

    pub fn set_traits(&mut self, traits: [u8; 6]) {
        [self.decisiveness, self.caution, self.patience, self.thrift, self.attachment, self.ambition] = traits;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_hold_what_the_record_does() {
        let person = Person {
            id: 1,
            mother: 2,
            father: 3,
            spouse: 4,
            born: -300,
            since: -20,
            home: 5,
            trade: 6,
            schooling: 7,
            female: true,
            reads: false,
            decisiveness: 8,
            caution: 51,
            patience: 102,
            thrift: 153,
            attachment: 51,
            ambition: 204,
            health: 13107,
            satisfaction: 10,
            used_security: 26214,
            used_family: 39321,
            used_standing: 52428,
            urge: 8192,
            provided: 11,
            security: 12,
            family: 51,
            standing: 13,
            grief: 102,
            children: 14,
            mind: 15,
            keeps: 160,
            earned: 17,
            came: -30,
            wish: 4096,
            used_rest: 13107,
            rests: 102,
            busy: 19,
            office: 18,
            grievance: 204,
        };
        let mut words = Words::<f32>::of(&[person]);
        assert_eq!((words.id(), words.spouse(), words.age(10) as i32, words.practice(10)), (1, 4, 310, 30.0));
        assert_eq!((words.trade(), words.schooling(), words.female(), words.reads()), (6, 1.75, 1, 0));
        let near = |a: &[f32], b: &[f32]| assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5), "{a:?} {b:?}");
        near(&[words.caution(), words.patience(), words.thrift(), words.ambition()], &[0.2, 0.4, 0.6, 0.8]);
        near(&[words.attachment(), words.stayed(10)], &[0.2, 40.0]);
        near(&[words.wish()], &[0.5]);
        near(&words.used(), &[0.4, 0.6, 0.8, 0.2]);
        near(&[words.rests(), words.grievance()], &[0.4, 0.8]);
        assert_eq!((words.busy(), words.office()), (19, 18));
        near(&[words.health(), words.urge(), words.family(), words.grief()], &[0.2, 1.0, 0.2, 0.4]);
        assert_eq!((words.children(), words.mind(), words.keeps(), words.earned()), (14.0, 15.0, 16.0, 17.0));

        // Written back as they were, nothing changes...
        let mut copy = [person];
        Words::<f32>::of(&[person]).put_back(&mut copy);
        assert_eq!(copy[0], person);
        // ...and each thing set changes only itself.
        words.set_health_and_satisfaction(1, 2);
        words.set_used([0.0, 1.0, 0.0, 1.0]);
        words.set_rests(0.2);
        words.set_urge(2.0);
        words.set_parts([3, 4, 5, 6]);
        words.set_grief(7);
        words.set_grievance(9);
        words.set_mind_and_keeps(8.0, 1.5);
        words.put_back(&mut copy);
        let mut expected = Person { health: 1, satisfaction: 2, used_security: 0, used_family: 65535, ..person };
        (expected.used_standing, expected.urge, expected.grief, expected.mind) = (0, 16384, 7, 8);
        (expected.provided, expected.security, expected.family, expected.standing) = (3, 4, 5, 6);
        (expected.keeps, expected.used_rest, expected.rests) = (15, 65535, 51);
        expected.grievance = 9;
        assert_eq!(copy[0], expected);
    }
}
