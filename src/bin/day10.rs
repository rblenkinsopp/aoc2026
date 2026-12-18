use aoc::prelude::*;

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';
const MAX_ROBOTS: usize = 12;

type State = [u16; MAX_ROBOTS];

struct Maze {
    start: u16,
    moves: Vec<Directions<u16>>,
    distance: Vec<u16>,
    towards_shelter: Vec<(usize, Direction)>,
}

impl Maze {
    fn new(grid: &Grid, shelter: usize) -> Self {
        let mut index = grid.shape().filled(u16::MAX);
        index[shelter] = 0;
        let mut tiles = vec![shelter];
        let mut distance = vec![0];
        let mut towards_shelter = vec![(0, Direction::Up)];
        let mut moves = vec![];
        let mut start = None;

        let mut cursor = 0;
        while let Some(&tile) = tiles.get(cursor) {
            let local = cursor as u16;
            if grid[tile] == ROBOT {
                assert!(start.is_none());
                start = Some(local);
            }

            // BONK: Don't move if the robot hits a crystal.
            let mut destinations = [local; 4];
            for direction in Direction::ALL {
                let next = grid.neighbour(tile, direction);
                if grid[next] == CRYSTAL {
                    continue;
                }
                if index[next] == u16::MAX {
                    index[next] = u16::try_from(tiles.len()).unwrap();
                    tiles.push(next);
                    distance.push(distance[cursor] + 1);
                    towards_shelter.push((cursor, direction.opposite()));
                } else {
                    assert_eq!(towards_shelter[cursor].0, index[next] as usize);
                }
                destinations[direction] = index[next];
            }
            moves.push(destinations);
            cursor += 1;
        }

        Self {
            start: start.unwrap(),
            moves,
            distance,
            towards_shelter,
        }
    }

    fn broadcast_bounds(&self, other: &Self) -> Vec<Vec<u16>> {
        let mut rows = Vec::with_capacity(self.moves.len());
        rows.push(other.distance.clone());
        for (i, &(parent, direction)) in self.towards_shelter.iter().enumerate().skip(1) {
            let parent_row = &rows[parent];
            let mut row = vec![0; other.moves.len()];
            row[0] = self.distance[i];
            for (j, &(other_parent, other_direction)) in
                other.towards_shelter.iter().enumerate().skip(1)
            {
                // A shortest common supersequence shares a step when both routes agree.
                row[j] = 1 + if direction == other_direction {
                    parent_row[other_parent]
                } else {
                    parent_row[j].min(row[other_parent])
                };
            }
            rows.push(row);
        }
        rows
    }
}

struct Pair {
    first: usize,
    second: usize,
    bounds: Vec<Vec<u16>>,
}

impl Pair {
    fn lower_bound(&self, tiles: &State) -> u16 {
        self.bounds[tiles[self.first] as usize][tiles[self.second] as usize]
    }
}

struct Region {
    mazes: Vec<Maze>,
}

impl Region {
    fn parse(input: Input) -> Self {
        let grid = input.to_grid(CRYSTAL);
        let mazes = grid
            .positions(SHELTER)
            .map(|shelter| Maze::new(&grid, shelter))
            .collect();
        Self { mazes }
    }

    fn fewest_instructions(&self) -> u64 {
        self.mazes
            .iter()
            .map(|maze| u64::from(maze.distance[maze.start as usize]))
            .sum()
    }

    fn fewest_broadcasts(&self) -> u64 {
        if self.mazes.len() == 1 {
            return self.fewest_instructions();
        }

        // Solving everything takes too long so pair them up and use the worst pair as a bound.
        let pairs = (0..self.mazes.len())
            .array_combinations()
            .map(|[first, second]| Pair {
                first,
                second,
                bounds: self.mazes[first].broadcast_bounds(&self.mazes[second]),
            })
            .collect_vec();
        self.a_star(&pairs)
    }

    // Bloody A*...again... this time actually efficient.
    fn a_star(&self, pairs: &[Pair]) -> u64 {
        let lower_bound = |tiles: &State| {
            pairs
                .iter()
                .map(|pair| pair.lower_bound(tiles))
                .max()
                .unwrap() as u32
        };

        let mut start = [0; MAX_ROBOTS];
        for (i, maze) in self.mazes.iter().enumerate() {
            start[i] = maze.start;
        }
        let mut best = HashMap::with_capacity(4096);
        best.insert(start, 0);
        let mut score = lower_bound(&start);
        // One broadcast changes the bound by at most one, so the score rises by 0, 1 or 2.
        let mut queue = [vec![(0, start)], vec![], vec![]];

        while queue.iter().any(|q| !q.is_empty()) {
            while let Some((broadcasts, tiles)) = queue[0].pop() {
                if tiles == [0; MAX_ROBOTS] {
                    return u64::from(broadcasts);
                }
                if broadcasts > best[&tiles] {
                    continue;
                }
                let broadcasts = broadcasts + 1;
                for direction in Direction::ALL {
                    let mut next = tiles;
                    for (tile, maze) in next.iter_mut().zip(&self.mazes) {
                        *tile = maze.moves[*tile as usize][direction];
                    }
                    let fewest = best.entry(next).or_insert(u32::MAX);
                    if broadcasts < *fewest {
                        *fewest = broadcasts;
                        let cost = broadcasts + lower_bound(&next);
                        queue[(cost - score) as usize].push((broadcasts, next));
                    }
                }
            }
            score += 1;
            queue.rotate_left(1);
        }
        unreachable!()
    }
}

#[aoc::main]
fn solve(input: Input) -> (u64, u64) {
    let regions = input.sections().map(Region::parse).collect_vec();

    let part1 = regions.iter().map(Region::fewest_instructions).product();
    let part2 = regions.iter().map(Region::fewest_broadcasts).product();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "};
    const SAMPLE_PART1_ANSWER: u64 = 48384;
    const SAMPLE_PART2_ANSWER: u64 = 11424;

    #[test]
    fn regions() {
        let fewest = |region| Region::parse(region).fewest_instructions();
        let regions = Input::sample(SAMPLE).sections().collect_vec();
        assert_eq!(fewest(regions[0]), 28);
        assert_eq!(fewest(regions[1]), 36);
        assert_eq!(fewest(regions[2]), 48);
    }

    #[test]
    fn broadcasts() {
        let fewest = |region| Region::parse(region).fewest_broadcasts();
        let regions = Input::sample(SAMPLE).sections().collect_vec();
        assert_eq!(fewest(regions[0]), 21);
        assert_eq!(fewest(regions[1]), 16);
        assert_eq!(fewest(regions[2]), 34);
    }

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
