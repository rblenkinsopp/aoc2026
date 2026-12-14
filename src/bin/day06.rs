use aoc::prelude::*;

const MAX_LIGHTS: usize = 10_000;
const ANCHORS: [(usize, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];
const TARGET: usize = 2026;

#[aoc::main]
fn solve(input: Input) -> (usize, String) {
    solve_anchored(input, ANCHORS, TARGET)
}

fn solve_anchored(input: Input, anchors: [(usize, Point); 3], target: usize) -> (usize, String) {
    let mut connections = vec![vec![]; MAX_LIGHTS];
    for line in input.lines() {
        let (light, connected) = line.as_str().split_once('-').unwrap();
        let light = light.parse::<usize>().unwrap();
        for other in connected.split(',') {
            let other = other.parse::<usize>().unwrap();
            connections[light].push(other);
            connections[other].push(light);
        }
    }

    // BFS for the number of steps to every light.
    let distances_from = |start: usize| {
        let mut distances = [i32::MAX; MAX_LIGHTS];
        distances[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(light) = queue.pop_front() {
            for &neighbour in &connections[light] {
                if distances[neighbour] == i32::MAX {
                    distances[neighbour] = distances[light] + 1;
                    queue.push_back(neighbour);
                }
            }
        }
        distances
    };

    // Corners only have two connections.
    let mut corners = connections
        .iter()
        .positions(|neighbours| neighbours.len() == 2);

    // I'm sure there must be a better way of doing this...
    let corner = corners.next().unwrap();
    let from_corner = distances_from(corner);
    let adjacent_corner = corners.min_by_key(|&other| from_corner[other]).unwrap();
    let from_adjacent_corner = distances_from(adjacent_corner);
    let side_length = from_corner[adjacent_corner];

    let position = |light: usize| {
        let (along, across) = (from_corner[light], from_adjacent_corner[light]);
        Point::new(
            (along - across + side_length) / 2,
            (along + across - side_length) / 2,
        )
    };
    let middle = Point::new(side_length / 2, side_length / 2);
    let part1 = (0..MAX_LIGHTS)
        .find(|&light| !connections[light].is_empty() && position(light) == middle)
        .unwrap();

    let (anchor, placed_anchor) = anchors[0];
    let anchor_position = position(anchor);
    let place = |light: usize, (u, v): (Point, Point)| {
        let offset = position(light) - anchor_position;
        placed_anchor + u * offset.x + v * offset.y
    };
    let axes = Point::ORTHOGONAL
        .into_iter()
        .cartesian_product(Point::ORTHOGONAL)
        .find(|&axes| {
            anchors
                .iter()
                .all(|&(light, placed)| place(light, axes) == placed)
        })
        .unwrap();
    let Point { x, y } = place(target, axes);

    (part1, format!("{x},{y}"))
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
    const SAMPLE_PART1_ANSWER: usize = 6;
    const SAMPLE_PART2_ANSWER: &str = "12,22";

    fn solve_sample(input: Input) -> (usize, String) {
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        solve_anchored(input, anchors, 7)
    }

    aoc::check_part1!(solve_sample, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve_sample, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
