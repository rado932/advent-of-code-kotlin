use advent_of_code::{read_input, time};

const INPUT_PREFIX: &str = "day04";
const UNKNOWN: char = '?';

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let test_input_2 = read_input(&format!("{INPUT_PREFIX}_test_2"));
    let input = read_input(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 16, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input_2);
    assert_eq!(test_answer_part2, 16, "part 2 failed");
    time(|| part2(&input));
}

fn part1(input: &[String]) -> i32 {
    input.iter().map(|barcode| barcode_to_print_instructions(barcode)).sum()
}

fn part2(input: &[String]) -> i32 {
    let barcode = input.concat();
    barcode_to_print_instructions(&barcode)
}

/// The shortest pattern length that, repeated and cut at the end, can produce the barcode; `?` matches any letter.
fn barcode_to_print_instructions(barcode: &String) -> i32 {
    let input: Vec<char> = barcode.chars().collect();
    let pattern_length = (1..=input.len())
        .find(|&length| repeats_with_length(&input, length))
        .unwrap_or(input.len());
    pattern_length as i32
}

fn repeats_with_length(input: &[char], length: usize) -> bool {
    (0..length).all(|slot| letter_for_slot_fits(input, slot, length))
}

fn letter_for_slot_fits(input: &[char], slot: usize, length: usize) -> bool {
    let mut expected = UNKNOWN;
    for index in (slot..input.len()).step_by(length) {
        if input[index] == UNKNOWN {
            continue;
        }

        if expected == UNKNOWN {
            expected = input[index];
        } else if input[index] != expected {
            return false;
        }
    }
    true
}
