use std::fmt::Display;
use std::path::Path;

use crate::input::Input;

#[macro_export]
macro_rules! check_part1 {
    ($($arguments:tt)*) => { $crate::__check_part!(part1 0: $($arguments)*); };
}

#[macro_export]
macro_rules! check_part2 {
    ($($arguments:tt)*) => { $crate::__check_part!(part2 1: $($arguments)*); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __check_part {
    ($default:ident $part:tt: $solve:path, $input:expr, $expected:expr) => {
        $crate::__check_part!($default $part: $default: $solve, $input, $expected);
    };
    ($default:ident $part:tt: $name:ident: $solve:path, $input:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!($solve($crate::Input::sample($input)).$part, $expected);
        }
    };
}

#[macro_export]
macro_rules! check_actual {
    ($solve:path) => {
        #[test]
        fn actual() {
            $crate::__private::check_actual(env!("CARGO_BIN_NAME"), $solve);
        }
    };
}

pub fn check_actual<A: Display, B: Display>(
    day: &str,
    solve: impl FnOnce(Input<'static>) -> (A, B),
) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let input = std::fs::read_to_string(data.join(format!("inputs/{day}.txt")));
    let answers = std::fs::read_to_string(data.join(format!("answers/{day}.txt")));
    let (Ok(input), Ok(answers)) = (input, answers) else {
        eprintln!("Skipping {day}: input or answers missing");
        return;
    };
    let (part1, part2) = solve(Input::sample(&input));
    let actual = [part1.to_string(), part2.to_string()];
    let expected = answers.lines().filter(|line| !line.is_empty());
    for (part, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(actual, expected, "Part {}", part + 1);
    }
}
