use aoc::prelude::*;

const PASSWORD_OFFSET: usize = 100000000000000;

#[aoc::main]
fn solve(input: Input) -> (String, String) {
    let (seed, start, length) = input.lines().collect_tuple().unwrap();
    let seed = seed.as_str().strip_prefix("Seed: ").unwrap().as_bytes();
    let start: usize = start
        .as_str()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = length
        .as_str()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();

    // The naive way of solving this explodes to TBs of memory so we have to work back from the
    // final position to the position in the original seed value.
    let password = |start: usize| {
        // This puzzle is 1 indexed so annoying -1's.
        (start - 1..start - 1 + length)
            .map(|mut position| {
                while position >= seed.len() {
                    let offset = position - seed.len();
                    let pass = (1 + 8 * offset).isqrt().div_ceil(2);
                    position = 2 * pass - 2 - (offset - pass * (pass - 1) / 2);
                }
                seed[position] as char
            })
            .collect::<String>()
    };

    let part1 = password(start);
    let part2 = password(start + PASSWORD_OFFSET);

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};
    const SAMPLE_PART1_ANSWER: &str = "dceacbed";
    const SAMPLE_PART2_ANSWER: &str = "edebcaac";

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
