use std::fmt::{Debug, Display};
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Instant;

/// Reads `rust/src/bin/<prefix>.txt`, next to the day's source file, parsing each line as `T`.
pub fn read_input<T>(file_name: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/bin")
        .join(format!("{file_name}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .lines()
        .map(parse_or_panic)
        .collect()
}

/// Reads the file as words separated by whitespace, parsing each word as `T`.
pub fn read_words<T>(file_name: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    read_input::<String>(file_name)
        .join(" ")
        .split_whitespace()
        .map(parse_or_panic)
        .collect()
}

pub fn read_chars(file_name: &str) -> Vec<char> {
    read_input::<String>(file_name).concat().chars().collect()
}

/// One inner `Vec` per line, indexed as `grid[x][y]`: `x` is the line, `y` the position in it.
pub fn read_grid(file_name: &str) -> Vec<Vec<char>> {
    read_input::<String>(file_name)
        .iter()
        .map(|line| line.chars().collect())
        .collect()
}

pub fn time<T: Display>(block: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = block();
    println!("{answer}");
    println!("{:?}", start.elapsed());
}

pub fn parse_or_panic<T>(text: &str) -> T
where
    T: FromStr,
    T::Err: Debug,
{
    text.parse()
        .unwrap_or_else(|error| panic!("cannot parse {text:?}: {error:?}"))
}
