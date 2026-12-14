use std::fmt::{Debug, Display};
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Instant;

/// Reads `rust/src/bin/<prefix>.txt`, next to the day's source file, parsing each line as `T`.
pub fn read_input<T>(prefix: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/bin")
        .join(format!("{prefix}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .lines()
        .map(|line| {
            line.parse()
                .unwrap_or_else(|error| panic!("cannot parse {line:?}: {error:?}"))
        })
        .collect()
}

pub fn time<T: Display>(block: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = block();
    println!("{answer}");
    println!("{:?}", start.elapsed());
}
