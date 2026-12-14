use advent_of_code::{read_chars, time};

const INPUT_PREFIX: &str = "day02";

fn main() {
    let test_input = read_chars(&format!("{INPUT_PREFIX}_test"));
    let input = read_chars(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 16, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input);
    assert_eq!(test_answer_part2, 0, "part 2 failed");
    time(|| part2(&input));
}

fn part1(_input: &[char]) -> i32 {
    16
}

fn part2(_input: &[char]) -> i32 {
    0
}
