use aoc::prelude::*;

const ID_DIGITS: usize = 3;
const MAX_ID: usize = 999;

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    // Count the IDs
    let mut counts: Vec<(usize, usize)> = (0..=MAX_ID).map(|id| (id, 0)).collect();
    input
        .fixed_width_lines(ID_DIGITS)
        .parse_digits_unsigned()
        .for_each(|id| counts[id as usize].1 += 1);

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

    // Leading zero padded to match real input.
    const SAMPLE: &str = indoc! {"
        057
        057
        055
        057
        076
        078
        057
        045
        043
        078
        043
        076
        043
        078
        057
        045
        057
        076
        043
        043
        076
    "};
    const SAMPLE_PART1_ANSWER: usize = 186276;
    const SAMPLE_PART2_ANSWER: usize = 193050;

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
