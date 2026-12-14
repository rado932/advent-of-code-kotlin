use advent_of_code::{read_grid, time};
use std::cmp::min;

const INPUT_PREFIX: &str = "day03";
const HASH: char = '#';

fn main() {
    let test_input = read_grid(&format!("{INPUT_PREFIX}_test"));
    let input = read_grid(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 5, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input);
    assert_eq!(test_answer_part2, 6, "part 2 failed");
    time(|| part2(&input));
}

fn part1(input: &[Vec<char>]) -> i64 {
    count_squares(input, false)
}

fn part2(input: &[Vec<char>]) -> i64 {
    count_squares(input, true)
}

fn count_squares(input: &[Vec<char>], include_rotated: bool) -> i64 {
    let mut total = 0;
    for (row, line) in input.iter().enumerate() {
        let max_delta = input.len() - 1 - row;
        for column in 0..line.len() {
            if line[column] != HASH {
                continue;
            }

            // check for straight squares
            for delta in 1..=min(line.len() - 1 - column, max_delta) {
                if line[column + delta] == HASH
                    && input[row + delta][column] == HASH
                    && input[row + delta][column + delta] == HASH
                {
                    total += 1;
                }
            }

            if !include_rotated {
                continue;
            }

            // check for rotated squares
            for down in 1..=min(column, max_delta) {
                for across in 1..=min(line.len() - 1 - column, max_delta - down) {
                    let right_row = row + down;
                    let right_column = column + across;
                    if input[right_row][right_column] == HASH
                        && input[row + across][column - down] == HASH
                        && input[right_row + across][right_column - down] == HASH
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}
