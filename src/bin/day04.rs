use aoc::prelude::*;

const WILDCARD: u8 = b'?';

fn shortest_pattern(barcode: &[u8]) -> usize {
    let fits = |period: usize| {
        (0..period).all(|slot| {
            let mut colours = barcode[slot..]
                .iter()
                .step_by(period)
                .filter(|&&cell| cell != WILDCARD);
            let first = colours.next();
            colours.all(|colour| Some(colour) == first)
        })
    };
    (1..).find(|&period| fits(period)).unwrap()
}

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    let mut long_barcode = Vec::with_capacity(input.len());
    let mut part1 = 0;
    for line in input.lines() {
        part1 += shortest_pattern(line.as_bytes());
        long_barcode.extend_from_slice(line.as_bytes());
    }
    (part1, shortest_pattern(&long_barcode))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE_PART2_INPUT: &str = indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "};

    #[test]
    fn part1() {
        assert_eq!(solve(Input::sample("rgbrgbrgbr")).0, 3);
        assert_eq!(solve(Input::sample("?rv")).0, 2);
        assert_eq!(solve(Input::sample("o??v???y")).0, 5);
        assert_eq!(solve(Input::sample("??bg?v??")).0, 4);
        assert_eq!(solve(Input::sample("??b?????")).0, 1);
        assert_eq!(solve(Input::sample("???")).0, 1);
    }

    aoc::check_part2!(solve, SAMPLE_PART2_INPUT, 16);
    aoc::check_actual!(solve);
}
