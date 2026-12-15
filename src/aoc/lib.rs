#![feature(portable_simd, slice_range, sync_unsafe_cell)]

mod check;
mod grid;
mod input;
mod memory;
mod parse;
pub mod prelude;
mod runtime;

pub use aoc_macros::{main, static_array};
pub use grid::{Cells, Direction, Directions, Grid, GridView, Point};
pub use input::{Delimiter, FixedWidthLines, Input, Lines, Split};
pub use memory::{BumpAllocator, StaticArray};
pub use parse::ParseInt;

#[doc(hidden)]
pub mod __private {
    pub use crate::check::check_actual;
    pub use crate::runtime::run;
}
