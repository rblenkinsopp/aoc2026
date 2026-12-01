use std::alloc::{GlobalAlloc, Layout};
use std::cell::{Cell, SyncUnsafeCell};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

const HEAP_SIZE: usize = 2 * 1024 * 1024 * 1024; // 2 GB
const ARENA_SIZE: usize = 2 * 1024 * 1024; // 2 MB

const PADDING: usize = 1;
const _: () = assert!(PADDING.is_power_of_two() && PADDING <= align_of::<Arena>());

// Aligned so that the first block starts on a multiple of the padding.
#[repr(align(64))]
struct Arena(SyncUnsafeCell<[u8; ARENA_SIZE]>);

#[cfg_attr(target_os = "linux", unsafe(link_section = ".lbss.arena"))]
static ARENA: Arena = Arena(SyncUnsafeCell::new([0; ARENA_SIZE]));
static ARENA_TAKEN: AtomicBool = AtomicBool::new(false);

/// Bump allocator, because not-freeing is freeing!
///
/// Starts with a statically allocated 2 MB arena, before moving to a large heap when required.
pub struct BumpAllocator;

impl BumpAllocator {
    #[inline(always)]
    fn with_heap<R>(use_heap: impl FnOnce(&Heap) -> R) -> R {
        thread_local! {
            static HEAP: Heap = const { Heap::new() };
        }
        HEAP.with(use_heap)
    }
}

unsafe impl GlobalAlloc for BumpAllocator {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        Self::with_heap(|heap| heap.allocate(layout))
    }

    #[inline]
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        Self::with_heap(|heap| heap.free(pointer, layout.size()));
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        Self::with_heap(|heap| heap.allocate_zeroed(layout))
    }

    #[inline]
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let resized = Self::with_heap(|heap| heap.resize(pointer, layout.size(), new_size));
        if resized || new_size <= layout.size() {
            return pointer;
        }
        // SAFETY: `GlobalAlloc::realloc` requires `new_size` to be non-zero and valid for the
        // alignment of `layout`. It also requires `pointer` to be a live block of `layout.size()`
        // bytes. The new block is separate from it and larger, so the copy stays inside both.
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let new_pointer = unsafe { self.alloc(new_layout) };
        if !new_pointer.is_null() {
            unsafe { new_pointer.copy_from_nonoverlapping(pointer, layout.size()) };
        }
        new_pointer
    }
}

struct Heap {
    start: Cell<*mut u8>,
    next: Cell<*mut u8>,
    end: Cell<*mut u8>,
    high: Cell<*mut u8>,
}

impl Heap {
    const fn new() -> Self {
        Heap {
            start: Cell::new(null_mut()),
            next: Cell::new(null_mut()),
            end: Cell::new(null_mut()),
            high: Cell::new(null_mut()),
        }
    }

    #[inline]
    fn allocate(&self, layout: Layout) -> *mut u8 {
        // Ensure a power of 2 alignment.
        let mask = layout.align() - 1;
        let mask = mask & !(PADDING - 1);
        let size = layout.size().next_multiple_of(PADDING);
        loop {
            let pointer = self.next.get().map_addr(|address| (address + mask) & !mask);
            let next = pointer.wrapping_add(size);
            if next <= self.end.get() {
                self.next.set(next);
                return pointer;
            }

            // Returns null if the heap cannot hold the block.
            if !self.grow() {
                return null_mut();
            }
        }
    }

    #[inline]
    fn allocate_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = self.allocate(layout);
        if !pointer.is_null() {
            let dirty = self.high.get().addr().saturating_sub(pointer.addr());
            // SAFETY: The dirty bytes are capped to the block that was just allocated.
            unsafe { pointer.write_bytes(0, dirty.min(layout.size())) };
        }
        pointer
    }

    #[inline]
    fn free(&self, pointer: *mut u8, size: usize) {
        if self.is_last(pointer, size) {
            self.rewind(pointer);
        }
    }

    #[inline]
    fn resize(&self, pointer: *mut u8, old_size: usize, new_size: usize) -> bool {
        let next = pointer.wrapping_add(new_size.next_multiple_of(PADDING));
        let resized = self.is_last(pointer, old_size) && next <= self.end.get();
        if resized {
            self.rewind(next);
        }
        resized
    }

    #[cold]
    fn grow(&self) -> bool {
        let size = self.end.get().addr() - self.start.get().addr();

        let (start, size) = if size == 0 && !ARENA_TAKEN.swap(true, Relaxed) {
            (ARENA.0.get().cast::<u8>(), ARENA_SIZE)
        } else if size != HEAP_SIZE
            && let Some(start) = Self::map()
        {
            (start, HEAP_SIZE)
        } else {
            return false;
        };

        self.start.set(start);
        self.next.set(start);
        self.end.set(start.wrapping_add(size));
        self.high.set(start);

        true
    }

    #[inline]
    fn is_last(&self, pointer: *mut u8, size: usize) -> bool {
        let end = pointer.wrapping_add(size.next_multiple_of(PADDING));
        pointer >= self.start.get() && end == self.next.get()
    }

    #[inline]
    fn rewind(&self, next: *mut u8) {
        self.high.set(self.high.get().max(self.next.get()));
        self.next.set(next);
    }

    #[cold]
    fn map() -> Option<*mut u8> {
        let protection = libc::PROT_READ | libc::PROT_WRITE;
        let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE;

        // SAFETY: This is a new anonymous mapping at an address the kernel picks and therefore
        // cannot overlap with any existing memory.
        let mapped = unsafe { libc::mmap(null_mut(), HEAP_SIZE, protection, flags, -1, 0) };
        if mapped == libc::MAP_FAILED {
            return None;
        }

        // Huge pages cut page faults for large allocations.
        #[cfg(target_os = "linux")]
        {
            const HUGE_PAGE: usize = 2 * 1024 * 1024; // 2 MB
            let start = mapped.addr().next_multiple_of(HUGE_PAGE);
            let length = mapped.addr() + HEAP_SIZE - start;
            // SAFETY: The range is page-aligned and inside the mapping.
            unsafe { libc::madvise(mapped.with_addr(start), length, libc::MADV_HUGEPAGE) };
        }

        Some(mapped.cast())
    }
}

pub struct StaticArray<T, const N: usize> {
    values: Mutex<[T; N]>,
    initial: T,
    used: AtomicBool,
}

impl<T: Copy, const N: usize> StaticArray<T, N> {
    pub const fn new(initial: T) -> Self {
        StaticArray {
            values: Mutex::new([initial; N]),
            initial,
            used: AtomicBool::new(false),
        }
    }

    #[inline]
    pub fn take(&self) -> MutexGuard<'_, [T; N]> {
        let mut values = self.values.lock().unwrap();
        if self.used.swap(true, Relaxed) {
            values.fill(self.initial);
        }
        values
    }
}
