use std::cell::SyncUnsafeCell;
use std::ffi::c_char;
use std::fmt::{Display, NumBuffer};
use std::io::{self, Write};
use std::slice;

use crate::input::{BLOCK, Input};

const INPUT_BUFFER_SIZE: usize = 1024 * 1024;

#[repr(align(64))]
struct InputBuffer(SyncUnsafeCell<[u8; INPUT_BUFFER_SIZE]>);

#[cfg_attr(target_os = "linux", unsafe(link_section = ".lbss.input"))]
static INPUT: InputBuffer = InputBuffer(SyncUnsafeCell::new([0; INPUT_BUFFER_SIZE]));

trait Answer {
    fn write_line(&self, out: &mut impl Write) -> io::Result<()>;
}

impl<T: Display> Answer for T {
    default fn write_line(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "{self}")
    }
}

impl Answer for &str {
    fn write_line(&self, out: &mut impl Write) -> io::Result<()> {
        out.write_all(self.as_bytes())?;
        out.write_all(b"\n")
    }
}

impl Answer for String {
    fn write_line(&self, out: &mut impl Write) -> io::Result<()> {
        self.as_str().write_line(out)
    }
}

macro_rules! impl_integer_answer {
    ($($ty:ty),*) => {$(
        impl Answer for $ty {
            fn write_line(&self, out: &mut impl Write) -> io::Result<()> {
                self.format_into(&mut NumBuffer::new()).write_line(out)
            }
        }
    )*};
}

impl_integer_answer!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

/// Runs the AoC solve function for a given day and outputs the answers.
///
/// # Safety
///
/// `path` must point to a valid, null-terminated C string, and this must be called at most once.
#[inline(always)]
pub unsafe fn run<A: Display, B: Display>(
    path: *const c_char,
    solve: impl FnOnce(Input<'static>) -> (A, B),
) -> ! {
    // Read the input from the supplied input file.
    // SAFETY: `path` points to a valid C string.
    // The buffer reads are always at most `INPUT_BUFFER_SIZE` which fits in `INPUT`.
    let input = {
        let file = unsafe { libc::open(path, libc::O_RDONLY) };
        assert!(file >= 0, "Failed to open input file");
        let buffer = INPUT.0.get().cast::<u8>();
        let length = unsafe { libc::read(file, buffer.cast(), INPUT_BUFFER_SIZE) } as usize;
        // Rejects read errors (-1 as usize) and leaves a full block for searches past the end.
        assert!(
            length <= INPUT_BUFFER_SIZE - BLOCK,
            "Failed to read input file or input too large"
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
        part1.write_line(&mut unwritten).unwrap();
        part2.write_line(&mut unwritten).unwrap();
        let length = capacity - unwritten.len();
        let written = unsafe { libc::write(libc::STDOUT_FILENO, answers.as_ptr().cast(), length) };
        assert_eq!(written, length as isize, "Failed to write answers");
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
        unsafe extern "C" fn main(
            argc: ::core::ffi::c_int,
            argv: *const *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int {
            assert!(argc >= 2, "Missing input file");
            // SAFETY: argc guarantees a second argument, and main calls run only once.
            unsafe { $crate::__private::run(*argv.add(1), $solve) }
        }
    };
}
