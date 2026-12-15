use std::alloc::{GlobalAlloc, Layout};
use std::cell::{Cell, SyncUnsafeCell};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const HEAP_SIZE: usize = 2 * 1024 * 1024 * 1024; // 2 GiB
const ARENA_SIZE: usize = 2 * 1024 * 1024; // 2 MiB
const _: () = assert!(ARENA_SIZE < HEAP_SIZE);

// Align the first block to a 64-byte boundary.
#[repr(align(64))]
struct Arena(SyncUnsafeCell<[u8; ARENA_SIZE]>);

#[cfg_attr(target_os = "linux", unsafe(link_section = ".lbss.arena"))]
static ARENA: Arena = Arena(SyncUnsafeCell::new([0; ARENA_SIZE]));
static ARENA_TAKEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static HEAP: Heap = const { Heap::new() };
}

/// Bump allocator, because not-freeing is freeing!
///
/// The first thread gets a static 2 MiB arena and each thread maps its own heap as needed.
pub struct BumpAllocator;

unsafe impl GlobalAlloc for BumpAllocator {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        HEAP.with(|heap| heap.allocate(layout))
    }

    #[inline]
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        HEAP.with(|heap| heap.free(pointer, layout.size()));
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        HEAP.with(|heap| heap.allocate_zeroed(layout))
    }

    #[inline]
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if HEAP.with(|heap| heap.resize_in_place(pointer, layout.size(), new_size)) {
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
    high: Cell<usize>,
}

impl Heap {
    const fn new() -> Self {
        Heap {
            start: Cell::new(null_mut()),
            next: Cell::new(null_mut()),
            end: Cell::new(null_mut()),
            high: Cell::new(0),
        }
    }

    #[inline]
    fn allocate(&self, layout: Layout) -> *mut u8 {
        // Round up to the power-of-two alignment guaranteed by Layout.
        let mask = layout.align() - 1;
        loop {
            let pointer = self.next.get().map_addr(|address| (address + mask) & !mask);
            let next = pointer.wrapping_add(layout.size());
            if next <= self.end.get() {
                self.next.set(next);
                return pointer;
            }

            // Returns null if the heap cannot hold the block.
            if !self.grow(layout.size()) {
                return null_mut();
            }
        }
    }

    #[inline]
    fn allocate_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = self.allocate(layout);
        if !pointer.is_null() {
            let dirty = self.high.get().saturating_sub(pointer.addr());
            if dirty == 0 {
                return pointer;
            }
            // SAFETY: The dirty bytes are capped to the block that was just allocated.
            unsafe { pointer.write_bytes(0, dirty.min(layout.size())) };
        }
        pointer
    }

    #[inline]
    fn free(&self, pointer: *mut u8, size: usize) {
        if self.is_last(pointer, size) {
            self.move_cursor(pointer);
        }
    }

    #[inline]
    fn resize_in_place(&self, pointer: *mut u8, old_size: usize, new_size: usize) -> bool {
        let next = pointer.wrapping_add(new_size);
        if self.is_last(pointer, old_size) && next <= self.end.get() {
            self.move_cursor(next);
            return true;
        }
        new_size <= old_size
    }

    #[cold]
    fn grow(&self, requested: usize) -> bool {
        let size = self.end.get().addr() - self.start.get().addr();

        if size == HEAP_SIZE || requested > HEAP_SIZE {
            return false;
        }

        let (start, size) =
            if size == 0 && requested <= ARENA_SIZE && !ARENA_TAKEN.swap(true, Relaxed) {
                (ARENA.0.get().cast::<u8>(), ARENA_SIZE)
            } else if let Some(start) = Self::map() {
                (start, HEAP_SIZE)
            } else {
                return false;
            };

        self.start.set(start);
        self.next.set(start);
        self.end.set(start.wrapping_add(size));
        self.high.set(start.addr());

        true
    }

    #[inline]
    fn is_last(&self, pointer: *mut u8, size: usize) -> bool {
        let end = pointer.wrapping_add(size);
        pointer >= self.start.get() && end == self.next.get()
    }

    #[inline]
    fn move_cursor(&self, next: *mut u8) {
        self.high.set(self.high.get().max(self.next.get().addr()));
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

        // Huge pages can reduce page faults for large allocations.
        #[cfg(target_os = "linux")]
        {
            const HUGE_PAGE: usize = 2 * 1024 * 1024; // 2 MiB
            let start = mapped.addr().next_multiple_of(HUGE_PAGE);
            let length = mapped.addr() + HEAP_SIZE - start;
            // SAFETY: The range is page-aligned and inside the mapping.
            unsafe { libc::madvise(mapped.with_addr(start), length, libc::MADV_HUGEPAGE) };
        }

        Some(mapped.cast())
    }
}
