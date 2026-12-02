#![feature(portable_simd)]

use aoc::prelude::*;
use std::simd::prelude::*;

const ID_DIGITS: usize = 3;
const MAX_ID: usize = 999;

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    // Use a pre-allocated static array to avoid heap allocations.
    let mut counts = static_array![0u16; MAX_ID + 1];
    input
        .fixed_width_lines(ID_DIGITS)
        .parse_digits_unsigned()
        .for_each(|id| counts[id as usize] += 1);

    let mut top_3 = [(0, 0); 3];
    let mut bottom_3 = [(u16::MAX, 0); 3];

    // Run through IDs in blocks of 8 and only update when above/below the top/bottom.
    // This seems to be a net-win as only ~9 blocks out of 125 actually change things.
    for (index, group) in counts.as_chunks::<8>().0.iter().enumerate() {
        let first_id = index * 8;
        let block = u16x8::from_array(*group);
        let above_top = block.simd_gt(Simd::splat(top_3[0].0));
        let below_bottom = (block - Simd::splat(1)).simd_lt(Simd::splat(bottom_3[2].0));

        if !(above_top | below_bottom).any() {
            continue;
        }

        std::hint::cold_path();
        for (id, &count) in (first_id..).zip(group) {
            if count > top_3[0].0 {
                top_3[0] = (count, id);
                top_3.sort_unstable();
            }

            let count = count.wrapping_sub(1);
            if count < bottom_3[2].0 {
                bottom_3[2] = (count, id);
                bottom_3.sort_unstable();
            }
        }
    }

    let part1 = top_3.iter().map(|&(_, id)| id).product();
    let part2 = bottom_3.iter().map(|&(_, id)| id).product();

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
