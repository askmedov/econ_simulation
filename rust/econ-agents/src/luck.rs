//! Chance, each person's own.
//!
//! A draw follows from the run's seed, who the person is, the quarter and
//! what is asked, and from nothing else. So a run comes out the same however
//! its people are shared out among cores, and two runs that differ in one
//! event share all their luck until it touches someone.

use crate::lanes::Lanes;

/// What a draw is for. Each has its own number, so that no two are alike.
#[derive(Clone, Copy, Debug)]
#[repr(u32)]
pub enum Ask {
    Ill = 1,
    Dies,
    Birth,
    Sex,
    /// How a child's traits differ from its parents' (six draws).
    Traits,
    TakenIn = 16,
    /// How a trade looks to somebody that day (a draw for each).
    Look = 24,
    /// Which places are heard of (three draws for each), and which of them a
    /// person weighs.
    Hear = 48,
    Weigh = 80,
    /// Who goes first among equals.
    Turn = 40,
    /// Which single people one meets, and how much one likes each of them.
    Meet = 96,
    Likes = 100,
    /// Whether a quarter at school was of any use to somebody grown.
    Learns = 104,
    /// Setting up a place (many draws, with numbers of their own).
    Founding = 128,
}

/// The luck of one quarter of one run.
#[derive(Clone, Copy, Debug)]
pub struct Luck {
    seed: u32,
    quarter: u32,
}

impl Luck {
    pub fn new(seed: u64, quarter: i32) -> Luck {
        Luck { seed: mix((seed ^ (seed >> 32)) as u32 ^ 0x51ED_270B), quarter: quarter as u32 }
    }

    /// The part of a draw that is the same for everybody.
    #[inline(always)]
    fn key(&self, what: u32) -> u32 {
        mix(self.seed ^ self.quarter.wrapping_mul(0x9E37_79B1) ^ what.wrapping_mul(0x7F4A_7C15))
    }

    /// From 0 up to 1, for several people at once; `which` when a question has
    /// several draws.
    #[inline(always)]
    pub(crate) fn draws<L: Lanes>(&self, id: L::Whole, ask: Ask, which: u32) -> L {
        let (shift, times) = (L::shift_right::<16>, L::times);
        let x = L::xor(times(id, L::whole(0x9E37_79B1)), L::whole(self.key(ask as u32 + which)));
        let x = times(L::xor(x, shift(x)), L::whole(0x85EB_CA6B));
        let x = times(L::xor(x, L::shift_right::<13>(x)), L::whole(0xC2B2_AE35));
        L::from_whole(L::shift_right::<8>(L::xor(x, shift(x)))) * L::all(1.0 / (1 << 24) as f32)
    }

    /// The same, for one person.
    pub fn draw(&self, id: u32, ask: Ask, which: u32) -> f32 {
        let x = mix(id.wrapping_mul(0x9E37_79B1) ^ self.key(ask as u32 + which));
        (x >> 8) as f32 / (1 << 24) as f32
    }
}

/// Spreads a number's bits over all of it. (MurmurHash3's last step.)
fn mix(x: u32) -> u32 {
    let x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    let x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    x ^ (x >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_are_even_and_unrelated_from_one_question_quarter_or_person_to_the_next() {
        let n = 100_000u32;
        let (now, next) = (Luck::new(1, 5), Luck::new(1, 6));
        let ill = |luck: &Luck, id| luck.draw(id, Ask::Ill, 0);
        for name in ["questions", "quarters", "people"] {
            let (mut mean, mut together, mut low) = (0.0f64, 0.0f64, 0);
            for i in 1..=n {
                let a = ill(&now, i);
                let b = match name {
                    "questions" => now.draw(i, Ask::Dies, 0),
                    "quarters" => ill(&next, i),
                    _ => ill(&now, i + 1),
                };
                assert!((0.0..1.0).contains(&a));
                mean += a as f64;
                together += (a as f64 - 0.5) * (b as f64 - 0.5) * 12.0;
                low += (a < 0.01) as u32;
            }
            let n = n as f64;
            assert!((mean / n - 0.5).abs() < 0.004, "{name}: mean {}", mean / n);
            assert!((together / n).abs() < 0.013, "{name}: correlation {}", together / n);
            assert!((low as f64 / n - 0.01).abs() < 0.0013, "{name}: {low} below a hundredth");
        }
    }

    #[test]
    fn one_person_draws_the_same_alone_or_among_several() {
        let luck = Luck::new(7, 3);
        for id in 1..1000 {
            assert_eq!(luck.draws::<f32>(id, Ask::Birth, 0), luck.draw(id, Ask::Birth, 0));
        }
    }
}
