use std::cell::SyncUnsafeCell;
use std::ffi::c_char;
use std::fmt::Display;
use std::io::Write;
use std::slice;

use crate::input::{BLOCK, Input};

const INPUT_BUFFER_SIZE: usize = 1024 * 1024;

#[repr(align(64))]
struct InputBuffer(SyncUnsafeCell<[u8; INPUT_BUFFER_SIZE]>);

#[cfg_attr(target_os = "linux", unsafe(link_section = ".lbss.input"))]
static INPUT: InputBuffer = InputBuffer(SyncUnsafeCell::new([0; INPUT_BUFFER_SIZE]));

/// Runs the AoC solve function for a given day and outputs the answers.
///
/// # Safety
///
/// `path` must be null or a C string, and this must be called at most once.
pub unsafe fn run<A: Display, B: Display>(
    path: *const c_char,
    solve: impl FnOnce(Input<'static>) -> (A, B),
) -> ! {
    // Read the input from the supplied input file.
    // SAFETY: `path` is a C string or null, and open will fail currently on null without reading it.
    // The buffer reads are always at most `INPUT_BUFFER_SIZE` which fits in `INPUT`.
    let input = {
        let file = unsafe { libc::open(path, libc::O_RDONLY) };
        assert!(file >= 0, "Failed to open input file");
        let buffer = INPUT.0.get().cast::<u8>();
        let length = unsafe { libc::read(file, buffer.cast(), INPUT_BUFFER_SIZE) };
        let length = usize::try_from(length).expect("Failed to read input file");
        // Leaves room after the input, as searches may load a block past its end.
        assert!(
            length + BLOCK <= INPUT_BUFFER_SIZE,
            "Input file is too large"
        );
        Input::new(unsafe { slice::from_raw_parts(buffer, length + BLOCK) })
    };

    // Solve the puzzle.
    let (part1, part2) = solve(input);

    // Format on the stack so stdout can be written in a single write.
    // SAFETY: `length` is at most the size of `answers`, so `write` only reads bytes within it.
    {
        let mut answers = [0; 128];
        let capacity = answers.len();
        let mut unwritten = &mut answers[..];
        write!(unwritten, "{part1}\n{part2}\n").expect("Answers are too long");
        let length = capacity - unwritten.len();
        let written = unsafe { libc::write(libc::STDOUT_FILENO, answers.as_ptr().cast(), length) };
        assert_eq!(
            usize::try_from(written),
            Ok(length),
            "Failed to write answers"
        );
    }

    // Exit without performing any clean-up for speed.
    // SAFETY: `_exit` is always safe to call.
    unsafe { libc::_exit(0) }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __main_impl {
    ($solve:ident) => {
        #[global_allocator]
        static ALLOCATOR: $crate::BumpAllocator = $crate::BumpAllocator;

        #[cfg(not(test))]
        #[unsafe(no_mangle)]
        extern "C" fn main(
            _argc: ::core::ffi::c_int,
            argv: *const *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int {
            // SAFETY: The arguments end with a null, so the second is a path or null.
            unsafe { $crate::__private::run(*argv.add(1), $solve) }
        }
    };
}
