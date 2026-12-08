#![feature(portable_simd)]

use aoc::prelude::*;
use std::simd::prelude::*;

const CELL_TREE: u8 = b'#';

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    let grid = input.as_bytes();
    let width = grid.iter().position(|&cell| cell == b'\n').unwrap();
    let rows = grid.chunks(width + 1);
    let height = rows.len();

    // Pre-compute SIMD bit masks from all starting x positions per row.
    let mut masks = vec![u64x2::splat(0); width * height];
    for (y, row) in rows.enumerate() {
        let mut mask: u128 = 0;
        for (x, &cell) in row[..width].iter().enumerate().rev() {
            mask = (mask << 1) | u128::from(cell == CELL_TREE);
            masks[x * height + y] = u64x2::from_le_bytes(mask.to_le_bytes().into());
        }
    }

    let mut part1 = 0;
    let mut part2 = 0;

    // Move a bounding box through the grid, rotating by offsetting along each edge.
    for x in (0..width).step_by(128) {
        for span in 1..(width - x).min(height) {
            let right = x + span;
            for offset in 0..span {
                for y in 0..height - span {
                    let mask_at = |x: usize, first_row: usize| {
                        let start = x * height + first_row;
                        masks[start..start + (height - span)][y]
                    };

                    let square_mask = mask_at(x + offset, 0)
                        & mask_at(right, offset)
                        & mask_at(right - offset, span)
                        & mask_at(x, span - offset);

                    if square_mask != u64x2::splat(0) {
                        std::hint::cold_path();
                        let squares = square_mask.count_ones().reduce_sum() as usize;
                        if offset == 0 {
                            part1 += squares;
                        }
                        part2 += squares;
                    }
                }
            }
        }
    }

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE_PART1_1SQUARE_1: &str = indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "};
    const SAMPLE_PART1_1SQUARE_2: &str = indoc! {"
        .#..#
        .....
        .....
        .#..#
        .....
    "};
    const SAMPLE_PART1_1SQUARE_3: &str = indoc! {"
        .....
        .....
        .##..
        .##..
        .....
    "};
    const SAMPLE_PART1_1SQUARE_4: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};
    const SAMPLE_PART1_2SQUARES_1: &str = indoc! {"
        #..#
        .##.
        .##.
        #..#
    "};
    const SAMPLE_PART1_2SQUARES_2: &str = indoc! {"
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "};
    const SAMPLE_PART1_2SQUARES_3: &str = indoc! {"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "};
    const SAMPLE_PART1_2SQUARES_4: &str = indoc! {"
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "};
    const SAMPLE_PART1_5SQUARES: &str = indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "};
    const SAMPLE_PART1_30SQUARES: &str = indoc! {"
        #####
        #####
        #####
        #####
        #####
    "};

    const SAMPLE_PART2_1SQUARE_1: &str = indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "};
    const SAMPLE_PART2_1SQUARE_2: &str = indoc! {"
        .#...
        ....#
        .....
        #....
        ...#.
    "};
    const SAMPLE_PART2_1SQUARE_3: &str = indoc! {"
        ..#..
        .....
        #...#
        .....
        ..#..
    "};
    const SAMPLE_PART2_1SQUARE_4: &str = indoc! {"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "};
    const SAMPLE_PART2_6SQUARES_1: &str = indoc! {"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "};
    const SAMPLE_PART2_6SQUARES_2: &str = indoc! {"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "};
    const SAMPLE_PART2_5SQUARES: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};
    const SAMPLE_PART2_196SQUARES: &str = indoc! {"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "};

    #[test]
    fn part1() {
        assert_eq!(solve(Input::sample(SAMPLE_PART1_1SQUARE_1)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_1SQUARE_2)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_1SQUARE_3)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_1SQUARE_4)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_2SQUARES_1)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_2SQUARES_2)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_2SQUARES_3)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_2SQUARES_4)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_5SQUARES)).0, 5);
        assert_eq!(solve(Input::sample(SAMPLE_PART1_30SQUARES)).0, 30);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1SQUARE_1)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1SQUARE_2)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1SQUARE_3)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1SQUARE_4)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_6SQUARES_1)).1, 6);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_6SQUARES_2)).1, 6);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_5SQUARES)).1, 5);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_196SQUARES)).1, 196);
    }

    aoc::check_actual!(solve);
}
