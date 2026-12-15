use std::simd::ToBytes;
use std::simd::prelude::*;

use crate::input::Input;

pub trait ParseInt: Sized {
    const SIMD_3_DIGITS: bool = false;
    fn parse_int(input: Input<'_>) -> Self;
}

#[inline(always)]
fn parse_up_to_4_digits(input: Input<'_>) -> Option<u32> {
    const ASCII_ZERO: u32 = 0x3030_3030;
    const DIGIT_BIAS: u32 = 0x7676_7676;
    const HIGH_BITS: u32 = 0x8080_8080;

    let len = input.len();
    if !(1..=4).contains(&len) {
        return None;
    }
    let digits = (u32::from_le_bytes(input.padded_prefix()) ^ ASCII_ZERO) << (8 * (4 - len));
    if (digits | digits.wrapping_add(DIGIT_BIAS)) & HIGH_BITS != 0 {
        return None;
    }
    let pairs = (digits.wrapping_mul((10 << 8) + 1) >> 8) & 0x00ff_00ff;
    Some(pairs.wrapping_mul((100 << 16) + 1) >> 16)
}

#[inline(always)]
pub(crate) fn parse_3_digit_block<T: TryFrom<u32>>(block: &[u8; 16]) -> [T; 4] {
    debug_assert!(
        block
            .as_chunks::<4>()
            .0
            .iter()
            .all(|line| line[..3].iter().all(u8::is_ascii_digit) && line[3] == b'\n')
    );
    let bytes = u8x16::from_array(*block);
    let digits = u32x4::from_le_bytes(bytes) & u32x4::splat(0x000f_0f0f);
    let pairs = (digits * u32x4::splat((10 << 8) + 1)) >> 8;
    let values = (pairs & u32x4::splat(0xff)) * u32x4::splat(10) + (digits >> 16);
    values
        .to_array()
        .map(|value| T::try_from(value).unwrap_or_else(|_| panic!("integer overflow")))
}

macro_rules! impl_parse_int {
    ($($ty:ty),*) => {$(
        impl ParseInt for $ty {
            const SIMD_3_DIGITS: bool = Self::MIN == 0 && Self::BITS >= 16;
            #[inline(always)]
            fn parse_int(input: Input<'_>) -> Self {
                if Self::BITS >= 16 && let Some(value) = parse_up_to_4_digits(input) {
                    return value as Self;
                }
                Self::from_ascii_bytes(input.as_bytes()).unwrap()
            }
        }
    )*};
}

impl_parse_int!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);
