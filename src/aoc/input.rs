use std::iter::Copied;
use std::ops::{Index, RangeBounds};
use std::simd::prelude::*;
use std::{fmt, slice};

use crate::grid::{Grid, GridView};
use crate::parse::{self, ParseInt};

pub(crate) const BLOCK: usize = 64;
pub(crate) type Mask = u64;

#[derive(Clone, Copy)]
pub struct Input<'a> {
    // Logical bytes followed by exactly BLOCK readable bytes, possibly from later lines.
    padded: &'a [u8],
}

impl<'a> Input<'a> {
    #[inline]
    pub(crate) fn new(padded: &'a [u8]) -> Self {
        assert!(padded.len() >= BLOCK);
        Input { padded }
    }

    #[inline]
    pub fn sample(text: &str) -> Input<'static> {
        let buffer = [text.as_bytes(), &[0; BLOCK]].concat().leak();
        Input::new(buffer)
    }

    #[inline]
    pub fn len(self) -> usize {
        self.padded.len() - BLOCK
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.padded.len() == BLOCK
    }

    #[inline]
    pub fn as_bytes(self) -> &'a [u8] {
        // SAFETY: new checks the minimum length and all subviews retain BLOCK bytes.
        unsafe { self.padded.get_unchecked(..self.len()) }
    }

    #[inline]
    pub(crate) fn padded_prefix<const N: usize>(self) -> [u8; N] {
        const { assert!(N <= BLOCK) };
        self.padded[..N].try_into().unwrap()
    }

    #[inline(always)]
    pub fn parse<T: ParseInt>(self) -> T {
        T::parse_int(self)
    }

    #[inline]
    pub fn bytes(self) -> Copied<slice::Iter<'a, u8>> {
        self.as_bytes().iter().copied()
    }

    #[inline(always)]
    pub fn blocks<const N: usize>(self) -> impl Iterator<Item = Simd<u8, N>> + 'a {
        const { assert!(N > 0 && N <= BLOCK) };
        // Round up to the next full chunk without yielding an extra chunk for exact multiples.
        let (chunks, _) = self.padded[..self.len() + N - 1].as_chunks::<N>();
        chunks.iter().copied().map(Simd::from_array)
    }

    #[inline]
    pub fn starts_with(self, prefix: impl AsRef<[u8]>) -> bool {
        self.as_bytes().starts_with(prefix.as_ref())
    }

    #[inline]
    pub fn strip_prefix(self, prefix: impl AsRef<[u8]>) -> Option<Self> {
        let prefix = prefix.as_ref();
        self.as_bytes().strip_prefix(prefix)?;
        Some(Input {
            padded: &self.padded[prefix.len()..],
        })
    }

    #[inline]
    pub fn strip_suffix(self, suffix: impl AsRef<[u8]>) -> Option<Self> {
        let bytes = self.as_bytes().strip_suffix(suffix.as_ref())?;
        Some(self.slice(..bytes.len()))
    }

    #[inline]
    pub fn split_once(self, delimiter: impl Delimiter) -> Option<(Self, Self)> {
        let bytes = delimiter.as_bytes();
        let at = self.find(bytes)?;
        Some((self.slice(..at), self.slice(at + bytes.len()..)))
    }

    #[inline]
    pub fn slice(self, range: impl RangeBounds<usize>) -> Self {
        let range = slice::range(range, ..self.len());
        Input {
            // SAFETY: slice::range checks both bounds against the logical length.
            padded: unsafe { self.padded.get_unchecked(range.start..range.end + BLOCK) },
        }
    }

    #[inline]
    pub fn as_grid(self) -> GridView<'a> {
        GridView::from_bytes(self.as_bytes())
    }

    #[inline]
    pub fn to_grid(self, border: u8) -> Grid {
        self.as_grid().to_grid(border)
    }

    #[inline]
    pub fn lines(self) -> Lines<'a> {
        Lines {
            input: self,
            start: 0,
            block: 0,
            rest: 0,
            found: 0,
        }
    }

    #[inline]
    pub fn fixed_width_lines(self) -> FixedWidthLines<'a> {
        let width = self.find_byte(b'\n').unwrap_or(self.len());
        assert!(
            (self.len() + 1) % (width + 1) <= 1,
            "Lines are not all that width"
        );
        FixedWidthLines {
            input: self,
            width,
            start: 0,
        }
    }

    #[inline]
    pub fn sections(self) -> Split<'a> {
        self.split(b"\n\n")
    }

    #[inline]
    pub fn split<D: Delimiter>(self, delimiter: D) -> Split<'a, D> {
        Split {
            rest: Some(self),
            delimiter,
        }
    }

    #[inline]
    fn trim_line_break(self) -> Self {
        match self.as_bytes().last() {
            Some(b'\n') => Input {
                padded: &self.padded[..self.padded.len() - 1],
            },
            _ => self,
        }
    }

    #[inline(always)]
    fn block(self, at: usize) -> u8x64 {
        assert!(at <= self.len());
        // SAFETY: even at the logical end there are BLOCK readable bytes.
        let chunk = unsafe { self.padded.get_unchecked(at..at + BLOCK) };
        u8x64::from_slice(chunk)
    }

    #[inline(never)]
    fn line_ends_in_tail(self, at: usize) -> Mask {
        let remaining = self.len() - at;
        let end = Mask::from(self.as_bytes().last() != Some(&b'\n')) << remaining;
        (self.block(at).match_mask(b'\n') & !(Mask::MAX << remaining)) | end
    }

    #[inline]
    fn find(self, delimiter: &[u8]) -> Option<usize> {
        match delimiter {
            [] => panic!("empty delimiter"),
            [byte] => self.find_byte(*byte),
            _ => self.find_bytes(delimiter),
        }
    }

    #[inline]
    fn find_byte(self, byte: u8) -> Option<usize> {
        let word = u64::from_le_bytes(self.padded_prefix());
        let x = word ^ u64::from_le_bytes([byte; 8]);
        let hits = x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080;
        let at = (hits.trailing_zeros() / 8) as usize;
        if at == 8 && self.len() > 8 {
            std::hint::cold_path();
            return self.slice(8..).find_bytes(&[byte]).map(|i| i + 8);
        }
        (at < self.len()).then_some(at)
    }

    #[inline]
    fn find_bytes(self, delimiter: &[u8]) -> Option<usize> {
        let back = delimiter.len().min(2) - 1;
        let (first, second) = (delimiter[0], delimiter[back]);
        let alone = if delimiter.len() == 1 { Mask::MAX } else { 0 };
        let mut before = 0;
        let mut base = 0;
        while base < self.len() {
            let block = self.block(base);
            let (firsts, seconds) = (block.match_mask(first), block.match_mask(second));
            let mut found = seconds & ((firsts << 1) | before | alone);
            before = firsts >> (BLOCK - 1);
            while found != 0 {
                let at = base + found.trailing_zeros() as usize - back;
                if at + delimiter.len() > self.len() {
                    return None;
                }
                if delimiter.len() <= 2 || self.as_bytes()[at..].starts_with(delimiter) {
                    return Some(at);
                }
                found &= found - 1;
            }
            base += BLOCK;
        }
        None
    }
}

impl PartialEq for Input<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl Eq for Input<'_> {}

impl std::hash::Hash for Input<'_> {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_bytes().hash(state)
    }
}

impl Index<usize> for Input<'_> {
    type Output = u8;

    #[inline]
    fn index(&self, at: usize) -> &u8 {
        &self.as_bytes()[at]
    }
}

impl fmt::Debug for Input<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&String::from_utf8_lossy(self.as_bytes()), formatter)
    }
}

impl<T: AsRef<[u8]> + ?Sized> PartialEq<&T> for Input<'_> {
    #[inline]
    fn eq(&self, other: &&T) -> bool {
        self.as_bytes() == other.as_ref()
    }
}

#[derive(Clone)]
pub struct Lines<'a> {
    input: Input<'a>,
    start: usize,
    block: usize,
    rest: usize,
    found: Mask,
}

impl<'a> Iterator for Lines<'a> {
    type Item = Input<'a>;

    #[inline(always)]
    fn next(&mut self) -> Option<Input<'a>> {
        let input = self.input;
        loop {
            if self.found != 0 {
                let end = self.block + self.found.trailing_zeros() as usize;
                self.found &= self.found - 1;
                // SAFETY: Line ends are found in order and none is past the end of the input.
                let padded = unsafe { input.padded.get_unchecked(self.start..end + BLOCK) };
                self.start = end + 1;
                return Some(Input { padded });
            }
            if self.rest + BLOCK > input.len() {
                if self.start >= input.len() {
                    return None;
                }
                self.found = input.line_ends_in_tail(self.rest);
            } else {
                self.found = input.block(self.rest).match_mask(b'\n');
            }
            self.block = self.rest;
            self.rest += BLOCK;
        }
    }
}

#[derive(Clone)]
pub struct FixedWidthLines<'a> {
    input: Input<'a>,
    width: usize,
    start: usize,
}

impl<'a> FixedWidthLines<'a> {
    #[inline(always)]
    pub fn map_parse<T: ParseInt + TryFrom<u32> + 'a>(self) -> impl Iterator<Item = T> + 'a {
        let (blocks, lines) = if self.width == 3 && T::SIMD_3_DIGITS {
            self.split_chunks::<16>()
        } else {
            (&[][..], self)
        };
        blocks
            .iter()
            .flat_map(parse::parse_3_digit_block::<T>)
            .chain(lines.map(Input::parse))
    }

    #[inline]
    fn split_chunks<const N: usize>(self) -> (&'a [[u8; N]], Self) {
        let remaining = self.input.slice(self.start.min(self.input.len())..);
        let (chunks, leftover) = remaining.as_bytes().as_chunks::<N>();
        let lines = FixedWidthLines {
            input: remaining.slice(remaining.len() - leftover.len()..),
            width: self.width,
            start: 0,
        };
        (chunks, lines)
    }
}

impl<'a> Iterator for FixedWidthLines<'a> {
    type Item = Input<'a>;

    #[inline(always)]
    fn next(&mut self) -> Option<Input<'a>> {
        let end = self.start + self.width;
        if self.start >= self.input.len() || end > self.input.len() {
            return None;
        }
        let line = self.input.slice(self.start..end);
        debug_assert!(!line.as_bytes().contains(&b'\n'));
        debug_assert!(
            self.input
                .as_bytes()
                .get(end)
                .is_none_or(|&byte| byte == b'\n')
        );
        self.start = end + 1;
        Some(line)
    }
}

pub trait Delimiter: Copy {
    fn as_bytes(&self) -> &[u8];
}

impl Delimiter for u8 {
    #[inline]
    fn as_bytes(&self) -> &[u8] {
        slice::from_ref(self)
    }
}

impl<T: AsRef<[u8]> + ?Sized> Delimiter for &T {
    #[inline]
    fn as_bytes(&self) -> &[u8] {
        (*self).as_ref()
    }
}

#[derive(Clone)]
pub struct Split<'a, D = &'a [u8]> {
    rest: Option<Input<'a>>,
    delimiter: D,
}

impl<D: Delimiter> Split<'_, D> {
    #[inline(always)]
    pub fn map_parse<T: ParseInt>(self) -> impl Iterator<Item = T> {
        self.map(Input::parse::<T>)
    }
}

impl<'a, D: Delimiter> Iterator for Split<'a, D> {
    type Item = Input<'a>;

    #[inline]
    fn next(&mut self) -> Option<Input<'a>> {
        let rest = self.rest?;
        match rest.split_once(self.delimiter) {
            Some((section, rest)) => {
                self.rest = Some(rest);
                Some(section)
            }
            None => {
                self.rest = None;
                Some(rest.trim_line_break())
            }
        }
    }
}

pub(crate) trait MatchMask {
    fn match_mask(self, byte: u8) -> Mask;
}

impl<const N: usize> MatchMask for Simd<u8, N> {
    #[inline(always)]
    fn match_mask(self, byte: u8) -> Mask {
        self.simd_eq(Simd::splat(byte)).to_bitmask()
    }
}
