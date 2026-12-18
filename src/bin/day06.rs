use aoc::prelude::*;

const MAX_LIGHTS: usize = 10000;
const ANCHORS: [(usize, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];
const TARGET: usize = 2026;

struct Connections {
    neighbours: Vec<[u16; 4]>,
    degree: Vec<u8>,
}

impl Connections {
    fn parse(input: Input) -> Self {
        // Connections are bidirectional so record them for both lights, along with the degree.
        let mut neighbours = vec![[0u16; 4]; MAX_LIGHTS];
        let mut degree = vec![0u8; MAX_LIGHTS];
        for line in input.lines() {
            let (light, connected) = line.split_once(b'-').unwrap();
            let light = light.parse::<usize>();
            for other in connected.split(b',').map_parse::<usize>() {
                for (from, to) in [(light, other), (other, light)] {
                    neighbours[from][degree[from] as usize] = to as u16;
                    degree[from] += 1;
                }
            }
        }
        Self { neighbours, degree }
    }

    fn trace_edge(&self) -> Vec<u16> {
        // Corners only have two connections so find one and trace an edge to fine another.
        let corner = self.degree.iter().position(|&d| d == 2).unwrap();
        let mut edge = vec![corner as u16, self.neighbours[corner][0]];
        while let &[.., previous, current] = edge.as_slice() {
            if self.degree[current as usize] == 2 {
                break;
            }
            let &next = self.neighbours[current as usize][..3]
                .iter()
                .find(|&&id| id != previous && self.degree[id as usize] < 4)
                .unwrap();
            edge.push(next);
        }
        edge
    }

    fn reconstruct_grid(&self) -> Grid<u16> {
        // Get the length of a side by tracing the edge, then construct a square grid from this.
        let edge = self.trace_edge();
        let width = edge.len();
        let mut grid = Grid::new(width, width, 0);
        for (x, light) in edge.into_iter().enumerate() {
            grid[x] = light;
        }

        // Use XORing to find missing neighbours.
        for pos in grid.all_positions().take(width * (width - 1)) {
            let [up, right, down, left] = grid.neighbours(pos);
            let [a, b, c, d] = self.neighbours[grid[pos] as usize];
            let all_neighbours = a ^ b ^ c ^ d;
            let known_neighbours = grid[up] ^ grid[left] ^ grid[right];
            grid[down] = all_neighbours ^ known_neighbours;
        }
        grid
    }
}

struct Lights {
    grid: Grid<u16>,
    origin: Point,
    x_axis: Point,
    y_axis: Point,
}

impl Lights {
    fn reconstruct(connections: &Connections, anchors: [(usize, Point); 3]) -> Self {
        let grid = connections.reconstruct_grid();

        // Use offsets from the first anchor to determine the orientation of the grid.
        let [(anchor, placed), second, third] =
            anchors.map(|(id, point)| (Self::position(&grid, id), point));
        let offsets = [second, third].map(|(local, world)| (local - anchor, world - placed));
        let (x_axis, y_axis) = Direction::ALL
            .map(Direction::point)
            .into_iter()
            .flat_map(|x| [(x, x.turn_left()), (x, x.turn_right())])
            .find(|&(x, y)| {
                offsets
                    .iter()
                    .all(|&(local, world)| x * local.x + y * local.y == world)
            })
            .unwrap();
        let origin = placed - x_axis * anchor.x - y_axis * anchor.y;
        Self {
            grid,
            origin,
            x_axis,
            y_axis,
        }
    }

    fn position(grid: &Grid<u16>, light: usize) -> Point {
        let pos = grid
            .all_positions()
            .find(|&pos| grid[pos] as usize == light)
            .unwrap();
        grid.point(pos)
    }

    fn centre(&self) -> usize {
        let middle = (self.grid.width() / 2) as i32;
        self.grid[Point::new(middle, middle)] as usize
    }

    fn locate(&self, light: usize) -> Point {
        let Point { x, y } = Self::position(&self.grid, light);
        self.origin + self.x_axis * x + self.y_axis * y
    }
}

#[aoc::main]
fn solve(input: Input) -> (usize, String) {
    solve_anchored(input, ANCHORS, TARGET)
}

fn solve_anchored(input: Input, anchors: [(usize, Point); 3], target: usize) -> (usize, String) {
    let connections = Connections::parse(input);
    let lights = Lights::reconstruct(&connections, anchors);

    let part1 = lights.centre();
    let Point { x, y } = lights.locate(target);
    let part2 = format!("{x},{y}");

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};
    const SAMPLE_ANCHORS: [(usize, Point); 3] = [
        (1, Point::new(11, 20)),
        (2, Point::new(10, 22)),
        (3, Point::new(12, 20)),
    ];
    const SAMPLE_PART1_ANSWER: usize = 6;
    const SAMPLE_PART2_ANSWER: &str = "12,22";

    fn solve_sample(input: Input) -> (usize, String) {
        solve_anchored(input, SAMPLE_ANCHORS, 7)
    }

    aoc::check_part1!(solve_sample, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve_sample, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
