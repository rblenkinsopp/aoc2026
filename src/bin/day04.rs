use aoc::prelude::*;

const WILDCARD: u8 = b'?';

fn shortest_pattern(barcode: &[u8]) -> usize {
    // 'roygbv' all have different low 5 bits so use that as a crude bitmask to filter.
    let colour = |cell: u8| u32::from(cell != WILDCARD) << (cell & 0b11111);
    let fits = |period: usize| {
        (0..period).all(|slot| {
            let mut seen_colours = 0;
            let mut cells = barcode[slot..].iter().step_by(period);
            cells.all(|&cell| {
                seen_colours |= colour(cell);
                seen_colours.count_ones() <= 1
            })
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
        long_barcode.extend(line.bytes());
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
