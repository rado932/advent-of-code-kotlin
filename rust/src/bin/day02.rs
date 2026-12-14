use advent_of_code::{read_chars, time};
use std::collections::HashMap;
use std::sync::LazyLock;

const INPUT_PREFIX: &str = "day02";
const START: char = 'r';

// Reverse of roygbv, so each move to the next colour group is close to a full lap.
const PART2_ORDER: &str = "rvbgyo";

fn main() {
    let test_input = read_chars(&format!("{INPUT_PREFIX}_test"));
    let test_input_2 = read_chars(&format!("{INPUT_PREFIX}_test_2"));
    let input = read_chars(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 16, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input_2);
    assert_eq!(test_answer_part2, 32, "part 2 failed");
    time(|| part2(&input));
}

fn part1(input: &[char]) -> i32 {
    let path = [&[START], input].concat();
    path.array_windows()
        .map(|&[start, end]| part1_movement_cost(start, end))
        .sum()
}

fn part2(input: &[char]) -> i32 {
    let mut previous = START;
    let mut total = 0;
    for colour in PART2_ORDER.chars() {
        let count = input.iter().filter(|&&character| character == colour).count() as i32;
        if count > 0 {
            total += part1_movement_cost(previous, colour) + (count - 1) * part1_movement_cost(colour, colour);
            previous = colour;
        }
    }
    total
}

fn part1_movement_cost(from: char, to: char) -> i32 {
    *PART1_MAP
        .get(&(from, to))
        .unwrap_or_else(|| panic!("no movement cost from {from} to {to}"))
}

// Steps forward along the repeating "roygbv" string; staying on the same letter means a full lap.
static PART1_MAP: LazyLock<HashMap<(char, char), i32>> = LazyLock::new(|| {
    HashMap::from([
        (('r', 'o'), 1), (('r', 'y'), 2), (('r', 'g'), 3), (('r', 'b'), 4), (('r', 'v'), 5), (('r', 'r'), 6),
        (('o', 'y'), 1), (('o', 'g'), 2), (('o', 'b'), 3), (('o', 'v'), 4), (('o', 'r'), 5), (('o', 'o'), 6),
        (('y', 'g'), 1), (('y', 'b'), 2), (('y', 'v'), 3), (('y', 'r'), 4), (('y', 'o'), 5), (('y', 'y'), 6),
        (('g', 'b'), 1), (('g', 'v'), 2), (('g', 'r'), 3), (('g', 'o'), 4), (('g', 'y'), 5), (('g', 'g'), 6),
        (('b', 'v'), 1), (('b', 'r'), 2), (('b', 'o'), 3), (('b', 'y'), 4), (('b', 'g'), 5), (('b', 'b'), 6),
        (('v', 'r'), 1), (('v', 'o'), 2), (('v', 'y'), 3), (('v', 'g'), 4), (('v', 'b'), 5), (('v', 'v'), 6),
    ])
});
