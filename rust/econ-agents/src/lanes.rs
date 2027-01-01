//! One way of writing a rule, for one person or for eight at once.
//!
//! A rule written with `Lanes` reads as if for one person. Run with `f32` it
//! is; run with `Eight` the processor's vector instructions work out eight
//! people together, more than twice as fast. Both give the same results to
//! the last bit: only steps that round alike are used (so none that multiply
//! and add in one).

use std::ops::{Add, Div, Mul, Sub};

/// People taken up at once, at most.
pub const MOST: usize = 8;
pub type Wholes = [u32; MOST];

pub trait Lanes:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Sized
{
    type Whole: Copy;
    type Yes: Copy;
    const N: usize;

    /// The nearest whole number. (From 0 up to 2^31.)
    fn to_whole(self) -> Self::Whole;
    fn store_whole(from: Self::Whole, to: &mut Wholes);
    /// Eight numbers for each person, turned round into eight people's first
    /// numbers, their second, and so on; and back.
    fn turn_round(rows: [&[u32; 8]; MOST]) -> [Self::Whole; 8];
    fn turn_round_shares(rows: [&[f32; 8]; MOST]) -> [Self; 8];
    fn turn_back(words: [Self::Whole; 8], rows: [&mut [u32; 8]; MOST]);
    fn all(x: f32) -> Self;
    fn whole(x: u32) -> Self::Whole;
    /// (Below 2^31.)
    fn from_whole(x: Self::Whole) -> Self;

    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn below(self, other: Self) -> Self::Yes;
    fn both(a: Self::Yes, b: Self::Yes) -> Self::Yes;
    fn not(a: Self::Yes) -> Self::Yes;
    #[inline(always)]
    fn either(a: Self::Yes, b: Self::Yes) -> Self::Yes {
        Self::not(Self::both(Self::not(a), Self::not(b)))
    }
    fn choose(yes: Self::Yes, a: Self, b: Self) -> Self;
    /// One bit for each person, the first lowest.
    fn bits(yes: Self::Yes) -> u32;

    fn times(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn plus(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn minus(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn xor(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn or(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn and(a: Self::Whole, mask: u32) -> Self::Whole;
    fn shift_right<const BY: i32>(a: Self::Whole) -> Self::Whole;
    fn shift_left<const BY: i32>(a: Self::Whole) -> Self::Whole;
    /// The lower and upper halves of a word, which may be below 0.
    fn low_signed(a: Self::Whole) -> Self::Whole;
    fn high_signed(a: Self::Whole) -> Self::Whole;
    /// Taken as numbers that may be below 0.
    fn clip(a: Self::Whole, low: i32, high: i32) -> Self::Whole;
    fn same(a: Self::Whole, b: Self::Whole) -> Self::Yes;
    /// `a` where `yes`, else 0.
    fn only(yes: Self::Yes, a: Self::Whole) -> Self::Whole;
    /// All the people's together.
    fn sum(a: Self::Whole) -> u64;
    /// Each person's entry of a table, whose length must be a power of two;
    /// numbers beyond it start again from its beginning.
    fn look_up<const LEN: usize>(table: &[f32; LEN], at: Self::Whole) -> Self;

    /// The part of a word that starts at a bit and is as long as `mask`.
    #[inline(always)]
    fn part<const FROM: i32>(word: Self::Whole, mask: u32) -> Self::Whole {
        Self::and(Self::shift_right::<FROM>(word), mask)
    }

    /// Without its sign.
    #[inline(always)]
    fn size(self) -> Self {
        self.max(Self::all(0.0) - self)
    }

    #[inline(always)]
    fn within(self, low: f32, high: f32) -> Self {
        self.max(Self::all(low)).min(Self::all(high))
    }
}

impl Lanes for f32 {
    type Whole = u32;
    type Yes = bool;
    const N: usize = 1;

    #[inline(always)]
    fn to_whole(self) -> u32 {
        (self + 0.5) as i32 as u32
    }
    #[inline(always)]
    fn store_whole(from: u32, to: &mut Wholes) {
        to[0] = from;
    }
    #[inline(always)]
    fn turn_round(rows: [&[u32; 8]; MOST]) -> [u32; 8] {
        *rows[0]
    }
    #[inline(always)]
    fn turn_round_shares(rows: [&[f32; 8]; MOST]) -> [f32; 8] {
        *rows[0]
    }
    #[inline(always)]
    fn turn_back(words: [u32; 8], rows: [&mut [u32; 8]; MOST]) {
        *rows[0] = words;
    }
    #[inline(always)]
    fn all(x: f32) -> f32 {
        x
    }
    #[inline(always)]
    fn whole(x: u32) -> u32 {
        x
    }
    #[inline(always)]
    fn from_whole(x: u32) -> f32 {
        x as i32 as f32
    }
    #[inline(always)]
    fn min(self, other: f32) -> f32 {
        if self < other {
            self
        } else {
            other
        }
    }
    #[inline(always)]
    fn max(self, other: f32) -> f32 {
        if self > other {
            self
        } else {
            other
        }
    }
    #[inline(always)]
    fn below(self, other: f32) -> bool {
        self < other
    }
    #[inline(always)]
    fn both(a: bool, b: bool) -> bool {
        a & b
    }
    #[inline(always)]
    fn not(a: bool) -> bool {
        !a
    }
    #[inline(always)]
    fn choose(yes: bool, a: f32, b: f32) -> f32 {
        if yes {
            a
        } else {
            b
        }
    }
    #[inline(always)]
    fn bits(yes: bool) -> u32 {
        yes as u32
    }
    #[inline(always)]
    fn times(a: u32, b: u32) -> u32 {
        a.wrapping_mul(b)
    }
    #[inline(always)]
    fn plus(a: u32, b: u32) -> u32 {
        a.wrapping_add(b)
    }
    #[inline(always)]
    fn minus(a: u32, b: u32) -> u32 {
        a.wrapping_sub(b)
    }
    #[inline(always)]
    fn xor(a: u32, b: u32) -> u32 {
        a ^ b
    }
    #[inline(always)]
    fn or(a: u32, b: u32) -> u32 {
        a | b
    }
    #[inline(always)]
    fn and(a: u32, mask: u32) -> u32 {
        a & mask
    }
    #[inline(always)]
    fn shift_left<const BY: i32>(a: u32) -> u32 {
        a << BY
    }
    #[inline(always)]
    fn low_signed(a: u32) -> u32 {
        a as i16 as i32 as u32
    }
    #[inline(always)]
    fn high_signed(a: u32) -> u32 {
        ((a as i32) >> 16) as u32
    }
    #[inline(always)]
    fn clip(a: u32, low: i32, high: i32) -> u32 {
        (a as i32).max(low).min(high) as u32
    }
    #[inline(always)]
    fn same(a: u32, b: u32) -> bool {
        a == b
    }
    #[inline(always)]
    fn only(yes: bool, a: u32) -> u32 {
        if yes {
            a
        } else {
            0
        }
    }
    #[inline(always)]
    fn sum(a: u32) -> u64 {
        a as u64
    }
    #[inline(always)]
    fn shift_right<const BY: i32>(a: u32) -> u32 {
        a >> BY
    }
    #[inline(always)]
    fn look_up<const LEN: usize>(table: &[f32; LEN], at: u32) -> f32 {
        const { assert!(LEN.is_power_of_two()) };
        table[at as usize & (LEN - 1)]
    }
}

#[cfg(target_arch = "x86_64")]
pub use eight::{can as can_take_eight, Eight};

/// Elsewhere people are taken one at a time, for now.
#[cfg(not(target_arch = "x86_64"))]
pub fn can_take_eight() -> bool {
    false
}

#[cfg(target_arch = "x86_64")]
mod eight {
    use super::{Lanes, Wholes, MOST};
    use std::arch::x86_64::*;
    use std::ops::{Add, Div, Mul, Sub};

    /// Whether this processor has the instructions (AVX2: PCs since about
    /// 2013).
    pub fn can() -> bool {
        is_x86_feature_detected!("avx2")
    }

    /// Eight people's numbers. Only for use once `can` has said yes, inside a
    /// function compiled for AVX2: that is what makes every `unsafe` here
    /// sound. (The loads and stores are of arrays of exactly eight.)
    #[derive(Clone, Copy)]
    pub struct Eight(__m256);

    macro_rules! operator {
        ($trait:ident, $name:ident, $instruction:ident) => {
            impl $trait for Eight {
                type Output = Eight;
                #[inline(always)]
                fn $name(self, other: Eight) -> Eight {
                    unsafe { Eight($instruction(self.0, other.0)) }
                }
            }
        };
    }
    operator!(Add, add, _mm256_add_ps);
    operator!(Sub, sub, _mm256_sub_ps);
    operator!(Mul, mul, _mm256_mul_ps);
    operator!(Div, div, _mm256_div_ps);

    impl Lanes for Eight {
        type Whole = __m256i;
        type Yes = __m256;
        const N: usize = MOST;

        #[inline(always)]
        fn to_whole(self) -> __m256i {
            unsafe { _mm256_cvttps_epi32(_mm256_add_ps(self.0, _mm256_set1_ps(0.5))) }
        }
        #[inline(always)]
        fn store_whole(from: __m256i, to: &mut Wholes) {
            unsafe { _mm256_storeu_si256(to.as_mut_ptr().cast(), from) }
        }
        #[inline(always)]
        fn turn_round(rows: [&[u32; 8]; MOST]) -> [__m256i; 8] {
            unsafe {
                let rows = rows.map(|row| _mm256_loadu_ps(row.as_ptr().cast()));
                transposed(rows).map(|column| _mm256_castps_si256(column))
            }
        }
        #[inline(always)]
        fn turn_round_shares(rows: [&[f32; 8]; MOST]) -> [Eight; 8] {
            unsafe { transposed(rows.map(|row| _mm256_loadu_ps(row.as_ptr()))).map(Eight) }
        }
        #[inline(always)]
        fn turn_back(words: [__m256i; 8], rows: [&mut [u32; 8]; MOST]) {
            unsafe {
                let turned = transposed(words.map(|word| _mm256_castsi256_ps(word)));
                for (row, numbers) in rows.into_iter().zip(turned) {
                    _mm256_storeu_ps(row.as_mut_ptr().cast(), numbers);
                }
            }
        }
        #[inline(always)]
        fn all(x: f32) -> Eight {
            unsafe { Eight(_mm256_set1_ps(x)) }
        }
        #[inline(always)]
        fn whole(x: u32) -> __m256i {
            unsafe { _mm256_set1_epi32(x as i32) }
        }
        #[inline(always)]
        fn from_whole(x: __m256i) -> Eight {
            unsafe { Eight(_mm256_cvtepi32_ps(x)) }
        }
        #[inline(always)]
        fn min(self, other: Eight) -> Eight {
            unsafe { Eight(_mm256_min_ps(self.0, other.0)) }
        }
        #[inline(always)]
        fn max(self, other: Eight) -> Eight {
            unsafe { Eight(_mm256_max_ps(self.0, other.0)) }
        }
        #[inline(always)]
        fn below(self, other: Eight) -> __m256 {
            unsafe { _mm256_cmp_ps::<_CMP_LT_OQ>(self.0, other.0) }
        }
        #[inline(always)]
        fn both(a: __m256, b: __m256) -> __m256 {
            unsafe { _mm256_and_ps(a, b) }
        }
        #[inline(always)]
        fn not(a: __m256) -> __m256 {
            unsafe { _mm256_xor_ps(a, _mm256_castsi256_ps(_mm256_set1_epi32(-1))) }
        }
        #[inline(always)]
        fn choose(yes: __m256, a: Eight, b: Eight) -> Eight {
            unsafe { Eight(_mm256_blendv_ps(b.0, a.0, yes)) }
        }
        #[inline(always)]
        fn bits(yes: __m256) -> u32 {
            unsafe { _mm256_movemask_ps(yes) as u32 }
        }
        #[inline(always)]
        fn times(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_mullo_epi32(a, b) }
        }
        #[inline(always)]
        fn plus(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_add_epi32(a, b) }
        }
        #[inline(always)]
        fn minus(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_sub_epi32(a, b) }
        }
        #[inline(always)]
        fn or(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_or_si256(a, b) }
        }
        #[inline(always)]
        fn and(a: __m256i, mask: u32) -> __m256i {
            unsafe { _mm256_and_si256(a, _mm256_set1_epi32(mask as i32)) }
        }
        #[inline(always)]
        fn shift_left<const BY: i32>(a: __m256i) -> __m256i {
            unsafe { _mm256_slli_epi32::<BY>(a) }
        }
        #[inline(always)]
        fn low_signed(a: __m256i) -> __m256i {
            unsafe { _mm256_srai_epi32::<16>(_mm256_slli_epi32::<16>(a)) }
        }
        #[inline(always)]
        fn high_signed(a: __m256i) -> __m256i {
            unsafe { _mm256_srai_epi32::<16>(a) }
        }
        #[inline(always)]
        fn clip(a: __m256i, low: i32, high: i32) -> __m256i {
            unsafe { _mm256_min_epi32(_mm256_max_epi32(a, _mm256_set1_epi32(low)), _mm256_set1_epi32(high)) }
        }
        #[inline(always)]
        fn same(a: __m256i, b: __m256i) -> __m256 {
            unsafe { _mm256_castsi256_ps(_mm256_cmpeq_epi32(a, b)) }
        }
        #[inline(always)]
        fn only(yes: __m256, a: __m256i) -> __m256i {
            unsafe { _mm256_and_si256(_mm256_castps_si256(yes), a) }
        }
        #[inline(always)]
        fn sum(a: __m256i) -> u64 {
            let mut each: Wholes = [0; MOST];
            Self::store_whole(a, &mut each);
            each.iter().map(|&x| x as u64).sum()
        }
        #[inline(always)]
        fn xor(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_xor_si256(a, b) }
        }
        #[inline(always)]
        fn shift_right<const BY: i32>(a: __m256i) -> __m256i {
            unsafe { _mm256_srli_epi32::<BY>(a) }
        }
        #[inline(always)]
        fn look_up<const LEN: usize>(table: &[f32; LEN], at: __m256i) -> Eight {
            const { assert!(LEN.is_power_of_two()) };
            // (the mask keeps every number within the table)
            unsafe {
                if LEN == MOST {
                    // A table that fits a register needn't be fetched entry by
                    // entry. (This looks at the last three bits only.)
                    return Eight(_mm256_permutevar8x32_ps(_mm256_loadu_ps(table.as_ptr()), at));
                }
                let at = _mm256_and_si256(at, _mm256_set1_epi32(LEN as i32 - 1));
                Eight(_mm256_i32gather_ps::<4>(table.as_ptr(), at))
            }
        }
    }

    /// Rows into columns: neighbours are paired up, then pairs, then fours.
    #[inline(always)]
    unsafe fn transposed(rows: [__m256; 8]) -> [__m256; 8] {
        unsafe {
            let [a, b, c, d, e, f, g, h] = rows;
            let (ab, ab2) = (_mm256_unpacklo_ps(a, b), _mm256_unpackhi_ps(a, b));
            let (cd, cd2) = (_mm256_unpacklo_ps(c, d), _mm256_unpackhi_ps(c, d));
            let (ef, ef2) = (_mm256_unpacklo_ps(e, f), _mm256_unpackhi_ps(e, f));
            let (gh, gh2) = (_mm256_unpacklo_ps(g, h), _mm256_unpackhi_ps(g, h));
            let low = [
                _mm256_shuffle_ps::<0x44>(ab, cd),
                _mm256_shuffle_ps::<0xEE>(ab, cd),
                _mm256_shuffle_ps::<0x44>(ab2, cd2),
                _mm256_shuffle_ps::<0xEE>(ab2, cd2),
            ];
            let high = [
                _mm256_shuffle_ps::<0x44>(ef, gh),
                _mm256_shuffle_ps::<0xEE>(ef, gh),
                _mm256_shuffle_ps::<0x44>(ef2, gh2),
                _mm256_shuffle_ps::<0xEE>(ef2, gh2),
            ];
            [
                _mm256_permute2f128_ps::<0x20>(low[0], high[0]),
                _mm256_permute2f128_ps::<0x20>(low[1], high[1]),
                _mm256_permute2f128_ps::<0x20>(low[2], high[2]),
                _mm256_permute2f128_ps::<0x20>(low[3], high[3]),
                _mm256_permute2f128_ps::<0x31>(low[0], high[0]),
                _mm256_permute2f128_ps::<0x31>(low[1], high[1]),
                _mm256_permute2f128_ps::<0x31>(low[2], high[2]),
                _mm256_permute2f128_ps::<0x31>(low[3], high[3]),
            ]
        }
    }
}
