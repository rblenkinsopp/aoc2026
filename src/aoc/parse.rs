use std::simd::ToBytes;
use std::simd::prelude::*;

use crate::input::{FixedWidthLines, Input};

impl<'a> FixedWidthLines<'a> {
    #[inline(always)]
    pub fn parse_digits_unsigned(self) -> impl Iterator<Item = u64> + 'a {
        let (blocks, lines) = if self.width() == 3 {
            self.split_chunks::<16>()
        } else {
            (&[][..], self)
        };
        let block_values = blocks.iter().flat_map(Self::parse_3_digit_block);
        let line_values = lines.map(Self::parse_line);
        block_values.chain(line_values)
    }

    #[inline(always)]
    fn parse_line(line: Input<'a>) -> u64 {
        let digits = line.bytes();
        digits.fold(0, |value, digit| value * 10 + u64::from(digit) - 48)
    }

    #[inline(always)]
    fn parse_3_digit_block(block: &[u8; 16]) -> [u64; 4] {
        let digits = u32x4::from_le_bytes(u8x16::from_array(*block)) & u32x4::splat(0x000f_0f0f);
        let pairs = (digits * u32x4::splat((10 << 8) + 1)) >> 8;
        let values = (pairs & u32x4::splat(0xff)) * u32x4::splat(10) + (digits >> 16);
        values.to_array().map(u64::from)
    }
}
