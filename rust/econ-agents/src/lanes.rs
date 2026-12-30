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
pub type Shares = [f32; MOST];
pub type Wholes = [u32; MOST];

pub trait Lanes:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Sized
{
    type Whole: Copy;
    type Yes: Copy;
    const N: usize;

    fn load(from: &Shares) -> Self;
    /// Puts them down to the nearest whole number. (From 0 up to 2^31.)
    fn store_whole(self, to: &mut Wholes);
    fn load_whole(from: &Wholes) -> Self::Whole;
    fn all(x: f32) -> Self;
    fn whole(x: u32) -> Self::Whole;
    /// (Below 2^31.)
    fn from_whole(x: Self::Whole) -> Self;

    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn below(self, other: Self) -> Self::Yes;
    fn both(a: Self::Yes, b: Self::Yes) -> Self::Yes;
    fn not(a: Self::Yes) -> Self::Yes;
    fn choose(yes: Self::Yes, a: Self, b: Self) -> Self;
    /// One bit for each person, the first lowest.
    fn bits(yes: Self::Yes) -> u32;

    fn times(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn xor(a: Self::Whole, b: Self::Whole) -> Self::Whole;
    fn shift_right<const BY: i32>(a: Self::Whole) -> Self::Whole;
    /// Each person's entry of a table, whose length must be a power of two;
    /// numbers beyond it start again from its beginning.
    fn look_up<const LEN: usize>(table: &[f32; LEN], at: Self::Whole) -> Self;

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
    fn load(from: &Shares) -> f32 {
        from[0]
    }
    #[inline(always)]
    fn store_whole(self, to: &mut Wholes) {
        to[0] = (self + 0.5) as i32 as u32;
    }
    #[inline(always)]
    fn load_whole(from: &Wholes) -> u32 {
        from[0]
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
    fn xor(a: u32, b: u32) -> u32 {
        a ^ b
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
    use super::{Lanes, Shares, Wholes, MOST};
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
        fn load(from: &Shares) -> Eight {
            unsafe { Eight(_mm256_loadu_ps(from.as_ptr())) }
        }
        #[inline(always)]
        fn store_whole(self, to: &mut Wholes) {
            unsafe {
                let whole = _mm256_cvttps_epi32(_mm256_add_ps(self.0, _mm256_set1_ps(0.5)));
                _mm256_storeu_si256(to.as_mut_ptr().cast(), whole)
            }
        }
        #[inline(always)]
        fn load_whole(from: &Wholes) -> __m256i {
            unsafe { _mm256_loadu_si256(from.as_ptr().cast()) }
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
                let at = _mm256_and_si256(at, _mm256_set1_epi32(LEN as i32 - 1));
                Eight(_mm256_i32gather_ps::<4>(table.as_ptr(), at))
            }
        }
    }
}
