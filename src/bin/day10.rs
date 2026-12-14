use aoc::prelude::*;

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

const UNREACHABLE: u32 = u32::MAX;

struct Region {
    tiles: Grid,
}

impl Region {
    fn parse(region: Input) -> Self {
        Self {
            tiles: region.to_grid(CRYSTAL),
        }
    }

    fn robots(&self) -> impl Iterator<Item = usize> {
        self.tiles.positions(ROBOT)
    }

    fn instructions_from(&self, start: usize) -> Grid<u32> {
        let mut instructions = Grid::new(self.tiles.width(), self.tiles.height(), UNREACHABLE);
        instructions[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(tile) = queue.pop_front() {
            for next in self.tiles.neighbours(tile) {
                if self.tiles[next] != CRYSTAL && instructions[next] == UNREACHABLE {
                    instructions[next] = instructions[tile] + 1;
                    queue.push_back(next);
                }
            }
        }
        instructions
    }

    fn fewest_instructions(&self) -> u64 {
        let shelters = self.tiles.positions(SHELTER).collect_vec();
        let instructions_to_shelters = self
            .robots()
            .map(|robot| {
                let instructions = self.instructions_from(robot);
                shelters
                    .iter()
                    .map(|&shelter| instructions[shelter])
                    .collect_vec()
            })
            .collect_vec();

        let mut fewest = vec![UNREACHABLE; 1 << shelters.len()];
        fewest[0] = 0;
        for taken in 0..fewest.len() {
            let robot = taken.count_ones() as usize;
            let Some(to_shelters) = instructions_to_shelters.get(robot) else {
                continue;
            };
            for (shelter, &instructions) in to_shelters.iter().enumerate() {
                if taken & 1 << shelter == 0 && instructions != UNREACHABLE {
                    let next = taken | 1 << shelter;
                    fewest[next] = fewest[next].min(fewest[taken].saturating_add(instructions));
                }
            }
        }
        *fewest.last().unwrap() as u64
    }

    fn fewest_broadcasts(&self) -> u64 {
        u64::from(Robots::new(self).a_star())
    }
}

struct Robots {
    robots: Vec<Robot>,
    pairs: Vec<Pair>,
}

impl Robots {
    fn new(region: &Region) -> Self {
        let robots = region
            .robots()
            .map(|robot| Robot::new(region, robot))
            .collect_vec();

        // Solving everything takes too long so pair them up and use the worst pair as a bound.
        // Friends! (Loners play with themselves).
        let pairs = (0..robots.len())
            .array_combinations()
            .chain((robots.len() == 1).then_some([0, 0]))
            .map(|[first, second]| Pair {
                first,
                second,
                broadcasts: robots[first].broadcasts_to_shelters(&robots[second]),
            })
            .collect();
        Self { robots, pairs }
    }

    // Bloody A*...again...
    fn a_star(&self) -> u32 {
        let start = self.start();
        let mut fewest = HashMap::from_iter([(start.clone(), 0)]);
        let mut queue = BinaryHeap::from([Reverse((self.lower_bound(&start), 0, start))]);
        while let Some(Reverse((_, broadcasts, tiles))) = queue.pop() {
            if self.sheltered(&tiles) {
                return broadcasts;
            }
            if broadcasts > fewest[&tiles] {
                continue;
            }
            let broadcasts = broadcasts + 1;
            for direction in Direction::ALL {
                let next = self.broadcast(&tiles, direction);
                let remaining = self.lower_bound(&next);
                if remaining != UNREACHABLE
                    && fewest.get(&next).is_none_or(|&best| broadcasts < best)
                {
                    fewest.insert(next.clone(), broadcasts);
                    queue.push(Reverse((broadcasts + remaining, broadcasts, next)));
                }
            }
        }
        unreachable!()
    }

    fn start(&self) -> Vec<usize> {
        self.robots.iter().map(|robot| robot.start).collect()
    }

    fn sheltered(&self, tiles: &[usize]) -> bool {
        tiles
            .iter()
            .zip(&self.robots)
            .all(|(&tile, robot)| tile == robot.shelter)
    }

    fn broadcast(&self, tiles: &[usize], direction: Direction) -> Vec<usize> {
        tiles
            .iter()
            .zip(&self.robots)
            .map(|(&tile, robot)| robot.moves[tile][direction])
            .collect()
    }

    fn lower_bound(&self, tiles: &[usize]) -> u32 {
        let broadcasts = |pair: &Pair| pair.broadcasts[tiles[pair.first]][tiles[pair.second]];
        self.pairs.iter().map(broadcasts).max().unwrap()
    }
}

struct Pair {
    first: usize,
    second: usize,
    broadcasts: Vec<Vec<u32>>,
}

struct Robot {
    start: usize,
    shelter: usize,
    moves: Vec<Directions<usize>>,
    previous: Vec<Directions<Vec<usize>>>,
}

impl Robot {
    fn new(region: &Region, robot: usize) -> Self {
        let tiles = &region.tiles;
        let instructions = region.instructions_from(robot);
        let reachable = tiles
            .all_positions()
            .filter(|&tile| instructions[tile] != UNREACHABLE)
            .collect_vec();
        let mut index = Grid::new(tiles.width(), tiles.height(), 0);
        for (local, &tile) in reachable.iter().enumerate() {
            index[tile] = local;
        }

        let moves = reachable
            .iter()
            .map(|&tile| {
                Directions::from_fn(|direction| {
                    let next = tiles.neighbour(tile, direction);
                    // BONK: Don't move if the robot hits a crystal.
                    index[if tiles[next] == CRYSTAL { tile } else { next }]
                })
            })
            .collect_vec();
        let mut previous = vec![Directions::from_fn(|_| Vec::new()); reachable.len()];
        for (tile, nexts) in moves.iter().enumerate() {
            for direction in Direction::ALL {
                previous[nexts[direction]][direction].push(tile);
            }
        }
        let shelter = reachable
            .iter()
            .find(|&&tile| tiles[tile] == SHELTER)
            .unwrap();
        Self {
            start: index[robot],
            shelter: index[*shelter],
            moves,
            previous,
        }
    }

    // Go backwards from robots that are already in shelters.
    fn broadcasts_to_shelters(&self, other: &Robot) -> Vec<Vec<u32>> {
        let mut broadcasts = vec![vec![UNREACHABLE; other.moves.len()]; self.moves.len()];
        broadcasts[self.shelter][other.shelter] = 0;
        let mut queue = VecDeque::from([(self.shelter, other.shelter)]);
        while let Some((tile, other_tile)) = queue.pop_front() {
            let before = broadcasts[tile][other_tile] + 1;
            for direction in Direction::ALL {
                let previous = self.previous[tile][direction].iter().copied();
                let other_previous = other.previous[other_tile][direction].iter().copied();
                for (from, other_from) in previous.cartesian_product(other_previous) {
                    if broadcasts[from][other_from] == UNREACHABLE {
                        broadcasts[from][other_from] = before;
                        queue.push_back((from, other_from));
                    }
                }
            }
        }
        broadcasts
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
