use std::cmp::Reverse;
use advent_of_code::{read_input, time};
use std::collections::{BinaryHeap, HashMap};

const INPUT_PREFIX: &str = "day01";

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let input = read_input(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 186276, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input);
    assert_eq!(test_answer_part2, 193050, "part 2 failed");
    time(|| part2(&input));
}

fn part1(_input: &[i32]) -> i32 {
    let top3 = top_n_frequent(_input, 3);
    top3.into_iter().product()
}

fn part2(_input: &[i32]) -> i32 {
    let bottom3 = top_n_infrequent(_input, 3);
    bottom3.into_iter().product()
}

fn top_n_frequent(numbers: &[i32], n: usize) -> Vec<i32> {
    let mut frequencies: HashMap<_, usize> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for &number in numbers {
        *frequencies.entry(number).or_default() += 1;
    }

    for (number, frequency) in frequencies {
        heap.push(Reverse((frequency, number)));
        if heap.len() > n {
            heap.pop();
        }
    }

    heap.into_iter()
        .map(|Reverse((_frequency, number))| number)
        .collect()
}

fn top_n_infrequent(numbers: &[i32], n: usize) -> Vec<i32> {
    let mut frequencies: HashMap<_, usize> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for &number in numbers {
        *frequencies.entry(number).or_default() += 1;
    }

    for (number, frequency) in frequencies {
        heap.push((frequency, number));
        if heap.len() > n {
            heap.pop();
        }
    }

    heap.into_iter()
        .map(|(_frequency, number)| number)
        .collect()
}
