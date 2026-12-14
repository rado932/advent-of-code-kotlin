use advent_of_code::{read_words, time};
use std::collections::HashSet;
use std::str::FromStr;

const INPUT_PREFIX: &str = "day05";
const EMPTY_DISPLAY: &str = "0";
const MAX_PRESSES: usize = 3;
const MAX_DIGITS: usize = 4;

fn main() {
    let test_input = read_words(&format!("{INPUT_PREFIX}_test"));
    let input = read_words(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 4268, "part 1 failed");
    time(|| part1(&input));

    let test_answer_part2 = part2(&test_input);
    assert_eq!(test_answer_part2, 35332647, "part 2 failed");
    time(|| part2(&input));
}

fn part1(input: &[MicrowaveButton]) -> i64 {
    let mut displays = HashSet::from([String::new()]);
    for _ in 0..MAX_PRESSES {
        displays = press_every_button(&displays, input);
    }
    let values: HashSet<i64> = displays
        .iter()
        .map(|display| display_as_number(display))
        .collect();
    values.iter().sum()
}

fn part2(input: &[MicrowaveButton]) -> i64 {
    let mut displays = HashSet::from([String::new()]);
    let mut finalised_displays = HashSet::from([String::new()]);

    while !displays.is_empty() {
        displays = press_every_button(&displays, input)
            .difference(&finalised_displays)
            .cloned()
            .collect();
        finalised_displays.extend(displays.iter().cloned());
    }

    let values: HashSet<i64> = finalised_displays
        .iter()
        .map(|display| display_as_number(display))
        .collect();
    values.iter().sum()
}

/// Every display as it is, plus the display after pressing each button once more.
fn press_every_button(displays: &HashSet<String>, buttons: &[MicrowaveButton]) -> HashSet<String> {
    let pressed = displays
        .iter()
        .flat_map(|display| buttons.iter().map(move |button| button.invoke(display)));
    displays.iter().cloned().chain(pressed).collect()
}

#[derive(Debug)]
enum MicrowaveButton {
    Additive(String),
    Multiplying(i64),
    Dividing(i64),
    Replacing { from: String, to: String },
    Octal,
    Backspace,
}

impl MicrowaveButton {
    /// Presses the button; a result above four digits is rejected and the display stays as it was.
    fn invoke(&self, current_value: &str) -> String {
        let result = self.press(current_value);
        if exceeds_max_digits(&result) {
            current_value.to_string()
        } else {
            result
        }
    }

    fn press(&self, current_value: &str) -> String {
        match self {
            MicrowaveButton::Additive(value) => format!("{current_value}{value}"),
            MicrowaveButton::Multiplying(value) => (display_as_number(current_value) * value).to_string(),
            MicrowaveButton::Dividing(value) => (display_as_number(current_value) / value).to_string(),
            MicrowaveButton::Replacing { from, to } => {
                let display = if current_value.is_empty() { EMPTY_DISPLAY } else { current_value };
                display.replace(from, to)
            }
            MicrowaveButton::Octal => format!("{:o}", display_as_number(current_value)),
            MicrowaveButton::Backspace => {
                let mut shortened = current_value.to_string();
                shortened.pop();
                shortened
            }
        }
    }
}

impl FromStr for MicrowaveButton {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let label = text
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| format!("not a button: {text}"))?;
        let button = if label == "oct" {
            MicrowaveButton::Octal
        } else if label == "bksp" {
            MicrowaveButton::Backspace
        } else if let Some(value) = label.strip_prefix('*') {
            MicrowaveButton::Multiplying(parse_value(value)?)
        } else if let Some(value) = label.strip_prefix('/') {
            MicrowaveButton::Dividing(parse_value(value)?)
        } else if let Some((from, to)) = label.split_once("->") {
            MicrowaveButton::Replacing {
                from: parse_digits(from)?,
                to: parse_digits(to)?,
            }
        } else {
            MicrowaveButton::Additive(parse_digits(label)?)
        };
        Ok(button)
    }
}

fn parse_value(text: &str) -> Result<i64, String> {
    text.parse()
        .map_err(|error| format!("cannot parse {text:?}: {error}"))
}

fn parse_digits(text: &str) -> Result<String, String> {
    if !text.is_empty() && text.chars().all(|character| character.is_ascii_digit()) {
        Ok(text.to_string())
    } else {
        Err(format!("not digits: {text:?}"))
    }
}

/// A leading 0 is not counted as a digit.
fn exceeds_max_digits(display: &str) -> bool {
    display.strip_prefix('0').unwrap_or(display).len() > MAX_DIGITS
}

/// An empty display, e.g. after backspace, counts as 0.
fn display_as_number(current_value: &str) -> i64 {
    if current_value.is_empty() {
        return 0;
    }
    parse_value(current_value).unwrap_or_else(|error| panic!("{error}"))
}
