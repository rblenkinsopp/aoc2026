use aoc::prelude::*;

const SHOVEL: &str = "SHOVEL";
const GIANT_X: &str = "X";

struct Equation<'a> {
    terms: HashMap<&'a [u8], i64>,
    constant: [i64; 2],
}

impl<'a> Equation<'a> {
    fn parse(line: Input<'a>) -> Self {
        let parse_xy = |text: Input| {
            let (x, y) = text.split_once(b',').unwrap();
            [x.parse(), y.parse()]
        };

        let (object, position) = line.split_once(" is ").unwrap();
        let object = object.as_bytes();
        let (terms, constant) = if let Some(xy) = position.strip_prefix("at ") {
            // A is at x,y.
            (vec![(object, 1)], parse_xy(xy))
        } else if let Some(names) = position.strip_prefix("between ") {
            // A is between B and C: express this as  2A - B - C = 0 to stay as integers
            let (first, second) = names.split_once(" and ").unwrap();
            (
                vec![(object, 2), (first.as_bytes(), -1), (second.as_bytes(), -1)],
                [0, 0],
            )
        } else {
            // A is +dx,+dy from B.
            let (offset, from) = position.split_once(" from ").unwrap();
            (vec![(object, 1), (from.as_bytes(), -1)], parse_xy(offset))
        };
        let terms = terms.into_iter().collect();
        Self { terms, constant }
    }

    fn substitute(&mut self, located: &HashMap<&'a [u8], Self>) {
        while let Some((object, known)) = self
            .terms
            .keys()
            .find_map(|object| located.get_key_value(object))
        {
            self.eliminate(object, known);
        }
    }

    fn eliminate(&mut self, object: &[u8], other: &Self) {
        let coefficient = self.terms[object];
        let other_coefficient = other.terms[object];
        for number in self.terms.values_mut().chain(&mut self.constant) {
            *number *= other_coefficient;
        }
        for (&other_object, &other_term) in &other.terms {
            *self.terms.entry(other_object).or_default() -= coefficient * other_term;
        }
        for (constant, other_constant) in self.constant.iter_mut().zip(other.constant) {
            *constant -= coefficient * other_constant;
        }
        self.terms.retain(|_, term| *term != 0);

        let divisor = self
            .terms
            .values()
            .chain(&self.constant)
            .copied()
            .fold(0, Self::gcd)
            .max(1);
        for number in self.terms.values_mut().chain(&mut self.constant) {
            *number /= divisor;
        }
    }

    fn gcd(a: i64, b: i64) -> i64 {
        if b == 0 { a.abs() } else { Self::gcd(b, a % b) }
    }
}

#[aoc::main]
fn solve(input: Input) -> (String, String) {
    let mut located = HashMap::new();
    for line in input.lines() {
        let mut equation = Equation::parse(line);
        equation.substitute(&located);
        let object = *equation.terms.keys().next().unwrap();
        located.insert(object, equation);
    }
    for object in located.keys().copied().collect_vec() {
        let mut equation = located.remove(object).unwrap();
        equation.substitute(&located);
        located.insert(object, equation);
    }

    let locate = |object: &str| {
        let object = object.as_bytes();
        // Find the object as the only unknown left.
        located
            .get(object)
            .filter(|equation| equation.terms.len() == 1)
            .map_or_default(|equation| {
                let coefficient = equation.terms[object];
                let [x, y] = equation.constant.map(|constant| constant / coefficient);
                format!("{x},{y}")
            })
    };

    let part1 = locate(SHOVEL);
    let part2 = locate(GIANT_X);

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    // Leading zero padded to match real input.
    const SAMPLE: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};
    const SAMPLE_PART1_ANSWER: &str = "10185,13797";

    #[test]
    fn parses_input() {
        let parse = |line| {
            let Equation { terms, constant } = Equation::parse(Input::sample(line));
            (
                terms
                    .into_iter()
                    .map(|(name, value)| (str::from_utf8(name).unwrap(), value))
                    .sorted()
                    .collect_vec(),
                constant,
            )
        };
        assert_eq!(
            parse("A is at 10606,13707"),
            (vec![("A", 1)], [10606, 13707])
        );
        assert_eq!(
            parse("B is +17,-161 from A"),
            (vec![("A", -1), ("B", 1)], [17, -161])
        );
        assert_eq!(
            parse("G is +0,-0 from H"),
            (vec![("G", 1), ("H", -1)], [0, 0])
        );
        assert_eq!(
            parse("D is between E and B"),
            (vec![("B", -1), ("D", 2), ("E", -1)], [0, 0])
        );
    }

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_actual!(solve);
}
