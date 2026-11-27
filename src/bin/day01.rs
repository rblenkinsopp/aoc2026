use aoc::prelude::*;

#[aoc::main]
fn solve(_input: Input) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        SAMPLE INPUT HERE.
    "};
    const SAMPLE_PART1_ANSWER: u64 = 0;
    const SAMPLE_PART2_ANSWER: u64 = 0;

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
