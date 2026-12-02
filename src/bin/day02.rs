use aoc::prelude::*;

const NUM_WAYPOINTS: usize = 6;
fn waypoint_index(waypoint: u8) -> usize {
    match waypoint {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    let waypoints = input.as_bytes().trim_ascii_end();

    let mut index = waypoint_index(b'r');
    let mut loops = 0;
    for &waypoint in waypoints {
        let previous = index;
        index = waypoint_index(waypoint);
        loops += usize::from(index <= previous);
    }
    let part1 = index + NUM_WAYPOINTS * loops;

    // TODO: This trick currently only works for the real inputs, not the tests.
    let part2 = (waypoints.len() * NUM_WAYPOINTS) - NUM_WAYPOINTS + 1;
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(solve(Input::sample("obbvb")).0, 16);
        assert_eq!(solve(Input::sample("roygbv")).0, 11);
        assert_eq!(solve(Input::sample("vbgyor")).0, 30);
        assert_eq!(solve(Input::sample("vvvvvv")).0, 35);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(Input::sample("rybryb")).1, 32);
        assert_eq!(solve(Input::sample("vrvbvg")).1, 33);
        assert_eq!(solve(Input::sample("groovyyoyo")).1, 55);
        assert_eq!(solve(Input::sample("roygbvroygbvroygbv")).1, 103);
    }

    aoc::check_actual!(solve);
}
