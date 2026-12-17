use std::collections::BTreeSet;
use advent_of_code::{read_input, time};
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
        .fold(BTreeSet::from([2026]), |candidates, instruction| {
            let next: BTreeSet<i64> = candidates
                .iter()
                .flat_map(|&candidate| instruction.invoke_rev(candidate))
                .collect();
            println!("{} candidates", next.len());
            next
        })
        .len() as i64
}

mod instruction {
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

        pub fn invoke_rev(&self, result_accumulator: i64) -> Vec<i64> {
            let accumulator = self.apply_operation_rev(result_accumulator);

            let mut possible_accumulators = Vec::new();
            if !self.precondition_holds(result_accumulator) {
                possible_accumulators.push(result_accumulator);
            }
            if self.precondition_holds(accumulator) {
                possible_accumulators.push(accumulator);
            }
            possible_accumulators
        }

        fn precondition_holds(&self, accumulator: i64) -> bool {
            match self.precondition {
                None => true,
                Some(Precondition::Below(value)) => accumulator < value,
                Some(Precondition::Above(value)) => accumulator > value,
            }
        }

        fn apply_operation(&self, accumulator: i64) -> i64 {
            match self.operation {
                Operation::Add(value) => accumulator + value,
                Operation::SubtractFrom(value) => value - accumulator,
            }
        }

        fn apply_operation_rev(&self, accumulator: i64) -> i64 {
            match self.operation {
                Operation::Add(value) => accumulator - value,
                Operation::SubtractFrom(value) => value - accumulator,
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

    fn parse_value(text: &str) -> Result<i64, String> {
        text.parse()
            .map_err(|error| format!("cannot parse {text:?}: {error}"))
    }
}
