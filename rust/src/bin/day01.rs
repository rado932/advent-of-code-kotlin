use advent_of_code::{read_input, time};

const INPUT_PREFIX: &str = "y2026/Day01";

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let input = read_input(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 0, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input);
    assert_eq!(test_answer_part2, 0, "part 2 failed");
    time(|| part2(&input));
}

fn part1(_input: &[String]) -> i64 {
    0
}

fn part2(_input: &[String]) -> i64 {
    0
}
