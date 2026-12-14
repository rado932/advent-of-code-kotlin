use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

/// Reads `<repo>/src/<prefix>.txt`, the same input files the Kotlin solutions use.
pub fn read_input(prefix: &str) -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../src")
        .join(format!("{prefix}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .lines()
        .map(String::from)
        .collect()
}

pub fn time<T: Display>(block: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = block();
    println!("{answer}");
    println!("{:?}", start.elapsed());
}
