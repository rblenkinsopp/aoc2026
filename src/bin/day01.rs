use aoc::prelude::*;

// Ids are always 3 digits with non-leading zeros.
const MIN_ID: usize = 100;
const MAX_ID: usize = 999;

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    // Count the IDs
    let mut counts: Vec<(usize, usize)> = (0..=MAX_ID).map(|id| (id, 0)).collect();
    input
        .lines()
        .for_each(|line| counts[line.as_str().parse::<usize>().unwrap()].1 += 1);

    // Sort IDs by count after removing unused counts for speed.
    counts.retain(|&(_, count)| count > 0);
    counts.sort_unstable_by_key(|&(_, count)| count);

    // Get the top 3 and bottom 3 IDs and return the product.
    let part1 = counts.iter().rev().take(3).map(|&(id, _)| id).product();
    let part2 = counts.iter().take(3).map(|&(id, _)| id).product();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};
    const SAMPLE_PART1_ANSWER: usize = 186276;
    const SAMPLE_PART2_ANSWER: usize = 193050;

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
