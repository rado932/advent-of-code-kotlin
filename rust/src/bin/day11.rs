use advent_of_code::{read_input, time};
use std::cmp::max;
use std::ops::RangeInclusive;
use instruction::Instruction;

const INPUT_PREFIX: &str = "day11";

fn main() {
    let test_input: Vec<Instruction> = read_input(&format!("{INPUT_PREFIX}_test"));
    let input: Vec<Instruction> = read_input(INPUT_PREFIX);

    assert_eq!(part1(&test_input), 3545, "part 1 failed");
    time(|| part1(&input));

    assert_eq!(part2(&test_input), 40, "part 2 failed");
    time(|| format!("{:?}", part2(&input)));
}

fn part1(input: &[Instruction]) -> i64 {
    input
        .iter()
        .fold(2026, |acc, instruction| instruction.invoke(acc))
}

fn part2(input: &[Instruction]) -> i64 {
    input
        .iter()
        .rev()
        .fold(vec![2026..=2026], |candidates, instruction| {
            merge_overlapping(
                candidates
                    .iter()
                    .flat_map(|range| instruction.invoke_rev(range))
                    .collect(),
            )
        })
        .iter()
        .map(|range| range.end() - range.start() + 1)
        .sum()
}

/// Sorts the ranges and joins those that overlap or touch, so no value is counted twice.
fn merge_overlapping(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    ranges.sort_by_key(|range| *range.start());
    let mut merged: Vec<RangeInclusive<i64>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(last) if *range.start() <= *last.end() + 1 => {
                let end = max(*last.end(), *range.end());
                *last = *last.start()..=end;
            }
            _ => merged.push(range),
        }
    }
    merged
}

mod instruction {
    use std::cmp::{max, min};
    use std::ops::RangeInclusive;
    use std::str::FromStr;

    const INSTRUCTION_PREFIX: &str = "acc = ";
    const PRECONDITION_SEPARATOR: &str = " if ";

    impl Instruction {
        pub fn invoke(&self, accumulator: i64) -> i64 {
            if self.precondition_holds(accumulator) {
                self.apply_operation(accumulator)
            } else {
                accumulator
            }
        }

        /// The accumulators that `invoke` turns into any of `results`: those it left unchanged
        /// (precondition fails) and those it operated on (precondition holds).
        pub fn invoke_rev(&self, results: &RangeInclusive<i64>) -> Vec<RangeInclusive<i64>> {
            let unchanged = self
                .failing_values()
                .and_then(|failing| intersection(results, &failing));
            let operated = intersection(&self.apply_operation_rev(results), &self.passing_values());
            unchanged.into_iter().chain(operated).collect()
        }

        fn precondition_holds(&self, accumulator: i64) -> bool {
            match self.precondition {
                None => true,
                Some(Precondition::Below(value)) => accumulator < value,
                Some(Precondition::Above(value)) => accumulator > value,
            }
        }

        fn passing_values(&self) -> RangeInclusive<i64> {
            match self.precondition {
                None => i64::MIN..=i64::MAX,
                Some(Precondition::Below(value)) => i64::MIN..=value - 1,
                Some(Precondition::Above(value)) => value + 1..=i64::MAX,
            }
        }

        fn failing_values(&self) -> Option<RangeInclusive<i64>> {
            match self.precondition {
                None => None,
                Some(Precondition::Below(value)) => Some(value..=i64::MAX),
                Some(Precondition::Above(value)) => Some(i64::MIN..=value),
            }
        }

        fn apply_operation(&self, accumulator: i64) -> i64 {
            match self.operation {
                Operation::Add(value) => accumulator + value,
                Operation::SubtractFrom(value) => value - accumulator,
            }
        }

        /// Both operations map a range onto a range: `Add` shifts it, `SubtractFrom` mirrors it.
        fn apply_operation_rev(&self, results: &RangeInclusive<i64>) -> RangeInclusive<i64> {
            match self.operation {
                Operation::Add(value) => results.start() - value..=results.end() - value,
                Operation::SubtractFrom(value) => value - results.end()..=value - results.start(),
            }
        }
    }

    // parsing logic

    #[derive(Debug, PartialEq)]
    pub struct Instruction {
        operation: Operation,
        precondition: Option<Precondition>,
    }

    #[derive(Debug, PartialEq)]
    enum Operation {
        Add(i64),
        SubtractFrom(i64),
    }

    #[derive(Debug, PartialEq)]
    enum Precondition {
        Below(i64),
        Above(i64),
    }

    impl FromStr for Instruction {
        type Err = String;

        fn from_str(text: &str) -> Result<Self, Self::Err> {
            let expression = text
                .strip_prefix(INSTRUCTION_PREFIX)
                .ok_or_else(|| format!("not an instruction: {text:?}"))?;
            let (operation, precondition) = match expression.split_once(PRECONDITION_SEPARATOR) {
                Some((operation, precondition)) => (operation, Some(precondition.parse()?)),
                None => (expression, None),
            };
            Ok(Instruction {
                operation: operation.parse()?,
                precondition,
            })
        }
    }

    impl FromStr for Operation {
        type Err = String;

        fn from_str(text: &str) -> Result<Self, Self::Err> {
            if let Some(value) = text.strip_prefix("acc + ") {
                Ok(Operation::Add(parse_value(value)?))
            } else if let Some(value) = text.strip_suffix(" - acc") {
                Ok(Operation::SubtractFrom(parse_value(value)?))
            } else {
                Err(format!("unknown operation: {text:?}"))
            }
        }
    }

    impl FromStr for Precondition {
        type Err = String;

        fn from_str(text: &str) -> Result<Self, Self::Err> {
            if let Some(value) = text.strip_prefix("acc < ") {
                Ok(Precondition::Below(parse_value(value)?))
            } else if let Some(value) = text.strip_prefix("acc > ") {
                Ok(Precondition::Above(parse_value(value)?))
            } else {
                Err(format!("unknown precondition: {text:?}"))
            }
        }
    }

    fn intersection(
        first: &RangeInclusive<i64>,
        second: &RangeInclusive<i64>,
    ) -> Option<RangeInclusive<i64>> {
        let start = max(*first.start(), *second.start());
        let end = min(*first.end(), *second.end());
        (start <= end).then_some(start..=end)
    }

    fn parse_value(text: &str) -> Result<i64, String> {
        text.parse()
            .map_err(|error| format!("cannot parse {text:?}: {error}"))
    }
}
