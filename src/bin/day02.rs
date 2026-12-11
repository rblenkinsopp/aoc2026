#![feature(portable_simd)]

use aoc::prelude::*;

const NUM_WAYPOINTS: usize = 6;
fn waypoint_index(waypoint: u8) -> usize {
    match waypoint {
        b'v' => 0,
        b'r' => 1,
        b'o' => 2,
        b'y' => 3,
        b'g' => 4,
        b'b' => 5,
        _ => unreachable!(),
    }
}

fn waypoint_sort_keys(block: u8x16) -> i8x16 {
    // Horrible Hack:
    // Abuse the fact we can convert the ASCII waypoints to correctly ordered sorting keys by
    // subtracting 8 and XOR'ing with 0x2c for each byte. This requires the waypoint order to be
    // rotated to vroygb, but it's a loop so it doesn't matter :).
    ((block - u8x16::splat(8)) ^ u8x16::splat(0x2c)).cast()
}

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    let waypoints = input.as_bytes().trim_ascii_end();

    // Indexes on our waypoint loop (staring at Red)
    let start = waypoint_index(b'r');
    let first = waypoint_index(*waypoints.first().unwrap());
    let last = waypoint_index(*waypoints.last().unwrap());

    // Assume we have to loop for every waypoint instruction and subtract when we don't actually;
    // Do this by a SIMD batch-compare of our ordered number, n, with n + 1 and count how many
    // don't require a loop (initial case has to be handled manually).
    let mut loops = waypoints.len() - usize::from(first > start);
    for (previous, current) in input.blocks().zip(input.slice(1..).blocks()) {
        let current_sort_keys = waypoint_sort_keys(current);
        let previous_sort_keys = waypoint_sort_keys(previous);
        loops -= current_sort_keys
            .simd_gt(previous_sort_keys)
            .to_bitmask()
            .count_ones() as usize;
    }
    let part1 = last + NUM_WAYPOINTS * loops - start;

    let backwards_from_start = b"rvbgyo";
    let furthest_back = (1..NUM_WAYPOINTS)
        .rev()
        .find(|&steps| waypoints.contains(&backwards_from_start[steps]))
        .unwrap_or(0);
    let part2 = waypoints.len() * NUM_WAYPOINTS - furthest_back;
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
