use advent_of_code::{parse_or_panic, read_input, time};
use std::collections::HashMap;

const INPUT_PREFIX: &str = "day08";
const PART2_START_SHIFT: usize = 100_000_000_000_000;

fn main() {
    let test_settings = Settings::parse(&read_input(&format!("{INPUT_PREFIX}_test")));
    let settings = Settings::parse(&read_input(INPUT_PREFIX));

    assert_eq!(part1(&test_settings), "dceacbed", "part 1 failed");
    time(|| part1(&settings));

    assert_eq!(part2(&test_settings), "edebcaac", "part 2 failed");
    time(|| part2(&settings));
}

fn part1(settings: &Settings) -> String {
    let mut buffer = settings.seed.clone();
    let needed_len = settings.password_length + settings.password_start;

    for turn in 0.. {
        if buffer.len() >= needed_len {
            break;
        }
        buffer = extend_buffer(&buffer, turn);
        // dbg!(&buffer);
    }

    buffer[settings.password_start-1..needed_len-1].to_string()
}

fn extend_buffer(current_buffer: &str, turn: usize) -> String {
    let reversed: String = current_buffer[turn..turn + turn + 1].chars().rev().collect();
    format!("{current_buffer}{reversed}")
}

/// Maps each password position back to the seed instead of building the buffer.
fn part2(settings: &Settings) -> String {
    let seed: Vec<char> = settings.seed.chars().collect();
    let first = settings.password_start + PART2_START_SHIFT - 1;
    (first..first + settings.password_length).map(|position| character_at(&seed, position)).collect()
}

/// Turn n (from 1) writes n characters from `seed_len + n(n−1)/2`, copying positions `n−1..=2n−2` reversed.
fn character_at(seed: &[char], position: usize) -> char {
    if position < seed.len() {
        return seed[position];
    }
    let write_id = position - seed.len();

    let turn = turn_that_wrote(write_id);
    let start_turn_id = turn * (turn - 1) / 2;

    let offset = write_id - start_turn_id;
    // The turn copies `turn` characters starting at position turn − 1 and appends them reversed, so offset 0 copies the end.
    let turn_source = (turn - 1)..=(turn - 1 + turn - 1);
    character_at(seed, turn_source.end() - offset)
}

/// The turn whose block holds appended character `id`; the √(2·id) estimate never overshoots, so it only steps up.
fn turn_that_wrote(id: usize) -> usize {
    let mut turn = (2 * id).isqrt();
    loop {
        let start_turn_id = turn * turn.saturating_sub(1) / 2;
        let end_turn_id = start_turn_id + turn;
        if (start_turn_id..end_turn_id).contains(&id) {
            return turn;
        }
        turn += 1;
    }
}

#[derive(Debug)]
struct Settings {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl Settings {
    /// Each line is `name: value`.
    fn parse(lines: &[String]) -> Self {
        let values: HashMap<&str, &str> = lines
            .iter()
            .map(|line| line.split_once(": ").unwrap_or_else(|| panic!("no `name: value` in {line:?}")))
            .collect();
        Settings {
            seed: values["Seed"].to_string(),
            password_start: parse_or_panic(values["Password start"]),
            password_length: parse_or_panic(values["Password length"]),
        }
    }
}
