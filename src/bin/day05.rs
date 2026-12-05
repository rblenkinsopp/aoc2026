use aoc::prelude::*;
#[derive(Clone, Copy)]
enum Button {
    Append(u32, u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn parse(label: &str) -> Self {
        let number = |text: &str| text.parse::<u32>().unwrap();
        if let Some(factor) = label.strip_prefix('*') {
            Button::Multiply(number(factor))
        } else if let Some(divisor) = label.strip_prefix('/') {
            Button::Divide(number(divisor))
        } else if let Some((from, to)) = label.split_once("->") {
            Button::Replace(number(from), number(to))
        } else {
            match label {
                "oct" => Button::Octal,
                "bksp" => Button::Backspace,
                digits => Button::Append(number(digits), 10u32.pow(digits.len() as u32)),
            }
        }
    }

    fn press(self, value: u32) -> u32 {
        match self {
            Button::Append(digits, scale) => value * scale + digits,
            Button::Multiply(factor) => value * factor,
            Button::Divide(divisor) => value / divisor,
            Button::Replace(from, to) => {
                Self::rebuild(value, 10, |digit| if digit == from { to } else { digit })
            }
            Button::Octal => Self::rebuild(value, 8, |digit| digit),
            Button::Backspace => value / 10,
        }
    }

    fn rebuild(mut value: u32, base: u32, map: impl Fn(u32) -> u32) -> u32 {
        let mut result = 0;
        let mut scale = 1;
        loop {
            result += map(value % base) * scale;
            value /= base;
            if value == 0 {
                return result;
            }
            scale *= 10;
        }
    }
}

const PRESSES: usize = 3;
const DISPLAY_LIMIT: usize = 10_000;

#[aoc::main]
fn solve(input: Input) -> (usize, usize) {
    let buttons = input
        .as_str()
        .split_ascii_whitespace()
        .map(|label| Button::parse(label.trim_matches(['[', ']'])))
        .collect_vec();

    // Part 1 naively.
    let mut reachable = vec![0];
    for _ in 0..PRESSES {
        reachable = reachable
            .iter()
            .flat_map(|&value| {
                buttons
                    .iter()
                    .map(move |button| button.press(value))
                    .chain([value])
            })
            .sorted_unstable()
            .dedup()
            .collect();
    }
    let part1 = reachable.iter().sum::<u32>() as usize;

    let mut seen = [false; DISPLAY_LIMIT];
    seen[0] = true;
    let mut unexplored = vec![0];
    while let Some(value) = unexplored.pop() {
        for next in buttons.iter().map(|button| button.press(value) as usize) {
            if next < DISPLAY_LIMIT && !seen[next] {
                seen[next] = true;
                unexplored.push(next as u32);
            }
        }
    }
    let part2 = (0..DISPLAY_LIMIT).filter(|&value| seen[value]).sum();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn buttons() {
        let press = |label: &str, value: u32| Button::parse(label).press(value);
        assert_eq!(press("3", 0), 3);
        assert_eq!(press("3", 3), 33);
        assert_eq!(press("*11", 0), 0);
        assert_eq!(press("*11", 123), 1353);
        assert_eq!(press("/7", 118), 16);
        assert_eq!(press("/7", 16), 2);
        assert_eq!(press("1->8", 101), 808);
        assert_eq!(press("0->8", 0), 8);
        assert_eq!(press("oct", 123), 173);
        assert_eq!(press("oct", 173), 255);
        assert_eq!(press("bksp", 26), 2);
        assert_eq!(press("bksp", 2), 0);
        assert_eq!(press("bksp", 0), 0);
    }

    aoc::check_part1!(solve, SAMPLE, 4268);
    aoc::check_part2!(solve, SAMPLE, 35332647);
    aoc::check_actual!(solve);
}
