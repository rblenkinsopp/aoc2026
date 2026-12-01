#![feature(portable_simd, sync_unsafe_cell)]

mod check;
mod input;
mod memory;
mod parse;
pub mod prelude;
mod runtime;

pub use aoc_macros::{main, static_array};
pub use input::{FixedWidthLines, Input, Lines, Sections};
pub use memory::{BumpAllocator, StaticArray};

#[doc(hidden)]
pub mod __private {
    pub use crate::check::{check_actual, with_room};
    pub use crate::runtime::run;
}
