use aoc::prelude::*;

const CELL_TREE: u8 = b'#';

struct Grid<'a> {
    data: &'a [u8],
    width: usize,
    height: usize,
}

impl<'a> Grid<'a> {
    fn from_input(input: &Input<'a>) -> Self {
        let data = input.as_bytes();
        let width = data
            .iter()
            .position(|&cell| cell == b'\n')
            .unwrap_or(data.len());
        let height = data.len().div_ceil(width + 1);

        Self {
            data,
            width,
            height,
        }
    }

    #[inline(always)]
    fn at(&self, (x, y): (usize, usize)) -> u8 {
        self.data[y * (self.width + 1) + x]
    }
}

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    let grid = Grid::from_input(&input);

    let mut part1 = 0;
    let mut part2 = 0;

    // Move a bounding box through the grid, rotating by offsetting along each edge.
    for y in 0..grid.height {
        for x in 0..grid.width {
            for span in 1..(grid.width - x).min(grid.height - y) {
                let right = x + span;
                let bottom = y + span;

                for offset in 0..span {
                    if grid.at((x + offset, y)) == CELL_TREE
                        && grid.at((right, y + offset)) == CELL_TREE
                        && grid.at((right - offset, bottom)) == CELL_TREE
                        && grid.at((x, bottom - offset)) == CELL_TREE
                    {
                        // Only record grid aligned for part1 and both for part2.
                        if offset == 0 {
                            part1 += 1;
                        }
                        part2 += 1;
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

    const SAMPLE_1_SQUARE_1: &str = indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "};
    const SAMPLE_1_SQUARE_2: &str = indoc! {"
        .#..#
        .....
        .....
        .#..#
        .....
    "};
    const SAMPLE_1_SQUARE_3: &str = indoc! {"
        .....
        .....
        .##..
        .##..
        .....
    "};
    const SAMPLE_1_SQUARE_4: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};
    const SAMPLE_2_SQUARES_1: &str = indoc! {"
        #..#
        .##.
        .##.
        #..#
    "};
    const SAMPLE_2_SQUARES_2: &str = indoc! {"
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "};
    const SAMPLE_2_SQUARES_3: &str = indoc! {"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "};
    const SAMPLE_2_SQUARES_4: &str = indoc! {"
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "};
    const SAMPLE_5_SQUARES: &str = indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "};
    const SAMPLE_30_SQUARES: &str = indoc! {"
        #####
        #####
        #####
        #####
        #####
    "};

    const SAMPLE_PART2_1_SQUARE_1: &str = indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "};
    const SAMPLE_PART2_1_SQUARE_2: &str = indoc! {"
        .#...
        ....#
        .....
        #....
        ...#.
    "};
    const SAMPLE_PART2_1_SQUARE_3: &str = indoc! {"
        ..#..
        .....
        #...#
        .....
        ..#..
    "};
    const SAMPLE_PART2_1_SQUARE_4: &str = indoc! {"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "};
    const SAMPLE_PART2_6_SQUARES_1: &str = indoc! {"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "};
    const SAMPLE_PART2_6_SQUARES_2: &str = indoc! {"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "};
    const SAMPLE_PART2_5_SQUARES: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};
    const SAMPLE_PART2_196_SQUARES: &str = indoc! {"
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
        assert_eq!(solve(Input::sample(SAMPLE_1_SQUARE_1)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_1_SQUARE_2)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_1_SQUARE_3)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_1_SQUARE_4)).0, 1);
        assert_eq!(solve(Input::sample(SAMPLE_2_SQUARES_1)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_2_SQUARES_2)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_2_SQUARES_3)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_2_SQUARES_4)).0, 2);
        assert_eq!(solve(Input::sample(SAMPLE_5_SQUARES)).0, 5);
        assert_eq!(solve(Input::sample(SAMPLE_30_SQUARES)).0, 30);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1_SQUARE_1)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1_SQUARE_2)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1_SQUARE_3)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_1_SQUARE_4)).1, 1);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_6_SQUARES_1)).1, 6);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_6_SQUARES_2)).1, 6);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_5_SQUARES)).1, 5);
        assert_eq!(solve(Input::sample(SAMPLE_PART2_196_SQUARES)).1, 196);
    }

    //aoc::check_actual!(solve);
}
