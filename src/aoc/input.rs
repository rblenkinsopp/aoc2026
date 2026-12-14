use std::iter::Copied;
use std::ops::Index;
use std::simd::prelude::*;
use std::slice::SliceIndex;
use std::{array, fmt, slice};

use crate::grid::{Grid, GridView};

pub(crate) const BLOCK: usize = 64;
pub(crate) type Mask = u64;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Input<'a> {
    bytes: &'a [u8],
}

impl<'a> Input<'a> {
    #[inline]
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Input { bytes }
    }

    #[inline]
    pub fn sample(text: &str) -> Input<'static> {
        let buffer = [text.as_bytes(), &[0; BLOCK]].concat().leak();
        Input::new(&buffer[..text.len()])
    }

    #[inline]
    pub fn len(self) -> usize {
        self.bytes.len()
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.bytes.is_empty()
    }

    #[inline]
    pub fn as_bytes(self) -> &'a [u8] {
        self.bytes
    }

    #[inline]
    pub fn as_str(self) -> &'a str {
        // SAFETY: AoC inputs are always ASCII.
        unsafe { str::from_utf8_unchecked(self.bytes) }
    }

    #[inline]
    pub fn bytes(self) -> Copied<slice::Iter<'a, u8>> {
        self.bytes.iter().copied()
    }

    #[inline(always)]
    pub fn blocks<const N: usize>(self) -> impl Iterator<Item = Simd<u8, N>> + 'a {
        const { assert!(N <= BLOCK) };
        self.bytes.chunks(N).map(|chunk| {
            let start = chunk.as_ptr().cast::<[u8; N]>();
            // SAFETY: Input includes at least BLOCK space after it.
            Simd::from_array(unsafe { start.read_unaligned() })
        })
    }

    #[inline]
    pub fn starts_with(self, prefix: &[u8]) -> bool {
        self.bytes.starts_with(prefix)
    }

    #[inline]
    pub fn strip_prefix(self, prefix: &[u8]) -> Option<Self> {
        let bytes = self.bytes.strip_prefix(prefix)?;
        Some(Input { bytes })
    }

    #[inline]
    pub fn split_once(self, delimiter: &[u8]) -> Option<(Self, Self)> {
        let at = self.find(delimiter)?;
        Some((self.slice(..at), self.slice(at + delimiter.len()..)))
    }

    #[inline]
    pub fn slice(self, range: impl SliceIndex<[u8], Output = [u8]>) -> Self {
        let bytes = &self.bytes[range];
        Input { bytes }
    }

    #[inline]
    pub fn as_grid(self) -> GridView<'a> {
        GridView::from_bytes(self.bytes)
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
        let width = self.find(b"\n").unwrap_or(self.len());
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
    pub fn split(self, delimiter: &'a [u8]) -> Split<'a> {
        Split {
            rest: Some(self),
            delimiter,
        }
    }

    #[inline]
    pub fn split_sections<const N: usize>(self) -> [Self; N] {
        let mut rest = self;
        array::from_fn(|index| {
            if index + 1 == N {
                return rest.trim_line_break();
            }
            let (section, after) = rest.split_once(b"\n\n").expect("Too few sections");
            rest = after;
            section
        })
    }

    #[inline]
    fn trim_line_break(self) -> Self {
        let bytes = self.bytes.strip_suffix(b"\n").unwrap_or(self.bytes);
        Input { bytes }
    }

    #[inline(always)]
    fn block(self, at: usize) -> u8x64 {
        let start = self.bytes[at..].as_ptr().cast::<[u8; BLOCK]>();
        // SAFETY: Every input has room for a block after it.
        u8x64::from_array(unsafe { start.read_unaligned() })
    }

    #[inline(never)]
    fn line_ends_in_tail(self, at: usize) -> Mask {
        let remaining = self.len() - at;
        let end = Mask::from(self.bytes.last() != Some(&b'\n')) << remaining;
        (self.block(at).match_mask(b'\n') & !(Mask::MAX << remaining)) | end
    }

    #[inline]
    fn find(self, delimiter: &[u8]) -> Option<usize> {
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
                if delimiter.len() <= 2 || self.bytes[at..].starts_with(delimiter) {
                    return Some(at);
                }
                found &= found - 1;
            }
            base += BLOCK;
        }
        None
    }
}

impl Index<usize> for Input<'_> {
    type Output = u8;

    #[inline]
    fn index(&self, at: usize) -> &u8 {
        &self.bytes[at]
    }
}

impl fmt::Debug for Input<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&String::from_utf8_lossy(self.bytes), formatter)
    }
}

impl<T: AsRef<[u8]> + ?Sized> PartialEq<&T> for Input<'_> {
    #[inline]
    fn eq(&self, other: &&T) -> bool {
        self.bytes == other.as_ref()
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
                let bytes = unsafe { input.bytes.get_unchecked(self.start..end) };
                self.start = end + 1;
                return Some(Input { bytes });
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
    #[inline]
    pub fn width(&self) -> usize {
        self.width
    }

    #[inline]
    pub fn split_chunks<const N: usize>(self) -> (&'a [[u8; N]], Self) {
        let remaining = self.input.slice(self.start..);
        let (chunks, leftover) = remaining.bytes.as_chunks::<N>();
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
        if end > self.input.len() {
            return None;
        }
        let line = self.input.slice(self.start..end);
        debug_assert!(!line.bytes.contains(&b'\n'));
        debug_assert!(self.input.bytes.get(end).is_none_or(|&byte| byte == b'\n'));
        self.start = end + 1;
        Some(line)
    }
}

#[derive(Clone)]
pub struct Split<'a> {
    rest: Option<Input<'a>>,
    delimiter: &'a [u8],
}

impl<'a> Iterator for Split<'a> {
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
