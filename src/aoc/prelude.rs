pub use crate::grid::{Direction, Directions, Grid, GridView, Point};
pub use crate::input::Input;
pub use crate::memory::StaticArray;
pub use crate::static_array;
pub use itertools::*;
use rustc_hash::FxBuildHasher;
pub use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
pub use std::cmp::{Ordering, Reverse};
pub use std::collections::*;
pub use std::simd::prelude::*;

pub trait HashCollectionExt: Sized {
    #[inline]
    fn new() -> Self {
        Self::with_capacity(0)
    }

    fn with_capacity(capacity: usize) -> Self;
}

impl<K, V> HashCollectionExt for HashMap<K, V> {
    #[inline]
    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, FxBuildHasher)
    }
}

impl<T> HashCollectionExt for HashSet<T> {
    #[inline]
    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, FxBuildHasher)
    }
}
