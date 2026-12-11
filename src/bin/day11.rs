use Comparison::{GreaterThan, LessThan};
use Operator::{Add, Subtract};
use aoc::prelude::*;

const ITEM_ID: i64 = 2026;
const EMPTY: Range = (1, 0);

type Range = (i64, i64);
type Counts = HashMap<(usize, Range), i64>;

#[derive(Clone, Copy)]
enum Comparison {
    LessThan,
    GreaterThan,
}

#[derive(Clone, Copy)]
enum Operator {
    Add,
    Subtract,
}

#[derive(Clone, Copy)]
struct Instruction {
    operator: Operator,
    value: i64,
    condition: Option<(Comparison, i64)>,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        // All lines start the same way.
        let line = line.strip_prefix("acc = ").unwrap();
        let (operation, condition) = match line.split_once(" if acc ") {
            Some((operation, condition)) => (operation, Some(condition)),
            None => (line, None),
        };
        let condition = condition.map(|condition| match condition.split_once(' ').unwrap() {
            ("<", value) => (LessThan, value.parse().unwrap()),
            (">", value) => (GreaterThan, value.parse().unwrap()),
            _ => unreachable!(),
        });

        // Form is either "acc + X" or "X - acc" so we can simplify here.
        let (operator, value) = match operation.strip_prefix("acc + ") {
            Some(value) => (Add, value),
            None => (Subtract, operation.strip_suffix(" - acc").unwrap()),
        };
        let value = value.parse().unwrap();
        Self {
            operator,
            value,
            condition,
        }
    }

    fn applies(&self, acc: i64) -> bool {
        match self.condition {
            None => true,
            Some((LessThan, value)) => acc < value,
            Some((GreaterThan, value)) => acc > value,
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        match self.operator {
            Add => acc + self.value,
            Subtract => self.value - acc,
        }
    }

    fn split(&self, (low, high): Range) -> [Range; 2] {
        match self.condition {
            None => [(low, high), EMPTY],
            Some((LessThan, value)) => [(low, high.min(value - 1)), (low.max(value), high)],
            Some((GreaterThan, value)) => [(low.max(value + 1), high), (low, high.min(value))],
        }
    }

    fn apply_to_range(&self, (low, high): Range) -> Range {
        match self.operator {
            Add => (self.apply(low), self.apply(high)),
            Subtract => (self.apply(high), self.apply(low)),
        }
    }
}

struct Program(Vec<Instruction>);

impl Program {
    fn run(&self, acc: i64) -> i64 {
        self.0.iter().fold(acc, |acc, instruction| {
            if instruction.applies(acc) {
                instruction.apply(acc)
            } else {
                acc
            }
        })
    }

    fn inputs_giving(&self, target: i64) -> i64 {
        // Workout a sensible starting range from the inputs.
        let values = self.0.iter().map(|instruction| instruction.value.abs());
        let bound = target.abs() + values.sum::<i64>();
        Self::count(&self.0, target, (-bound, bound), &mut Counts::default())
    }

    fn count(instructions: &[Instruction], target: i64, range: Range, counts: &mut Counts) -> i64 {
        let (low, high) = range;
        if low > high {
            return 0;
        }
        let Some((instruction, rest)) = instructions.split_first() else {
            return i64::from((low..=high).contains(&target));
        };
        let key = (instructions.len(), range);
        if let Some(&count) = counts.get(&key) {
            return count;
        }
        let [applied, skipped] = instruction.split(range);
        let count = Self::count(rest, target, instruction.apply_to_range(applied), counts)
            + Self::count(rest, target, skipped, counts);
        counts.insert(key, count);
        count
    }
}

#[aoc::main]
fn solve(input: Input) -> (i64, i64) {
    let program = Program(
        input
            .lines()
            .map(|line| Instruction::parse(line.as_str()))
            .collect(),
    );

    let part1 = program.run(ITEM_ID);
    let part2 = program.inputs_giving(ITEM_ID);

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "};
    const SAMPLE_PART1_ANSWER: i64 = 3545;
    const SAMPLE_PART2_ANSWER: i64 = 40;

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
