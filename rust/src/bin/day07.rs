use advent_of_code::{read_input, time};
use regex::Regex;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::LazyLock;

const INPUT_PREFIX: &str = "day07";

static AT_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) is at ([+-]?\d+),([+-]?\d+)$").unwrap());
static OFFSET_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)$").unwrap());
static BETWEEN_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap());

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let input = read_input(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, (10185,13797), "part 1 failed");
    time(|| {
        let (x, y) = part1(&input);
        format!("{x},{y}")
    });
}

fn part1(input: &[Relation]) -> (i64, i64) {
    let statements_by_element = statements_by_element(input);
    find_coordinates(&statements_by_element, "SHOVEL", &[]).expect("no route places SHOVEL")
}

/// Tries the element's statements in order, skipping used ones, and backs off from a dead end.
fn find_coordinates(
    statements: &HashMap<&str, Vec<Statement>>,
    name: &str,
    used_statements: &[usize],
) -> Option<(i64, i64)> {
    statements
        .get(name)
        .into_iter()
        .flatten()
        .filter(|statement| !used_statements.contains(&statement.id))
        .find_map(|statement| {
            let used_statements = [used_statements, &[statement.id]].concat();
            resolve(statements, statement, &used_statements)
        })
}

fn resolve(
    statements: &HashMap<&str, Vec<Statement>>,
    statement: &Statement,
    used_statements: &[usize],
) -> Option<(i64, i64)> {
    let find = |name: &str| find_coordinates(statements, name, used_statements);
    match &statement.relation {
        Relation::At { x, y, .. } => Some((*x, *y)),
        Relation::Offset { x, y, from, .. } => {
            let (from_x, from_y) = find(from)?;
            Some((from_x + x, from_y + y))
        }
        Relation::Between { element, first, second } => {
            let (first_x, first_y) = find(first)?;
            let (second_x, second_y) = find(second)?;
            if (first_x + second_x) % 2 != 0 || (first_y + second_y) % 2 != 0 {
                panic!("rounding: {element} is between ({first_x},{first_y}) and ({second_x},{second_y})")
            }
            Some(((first_x + second_x) / 2, (first_y + second_y) / 2))
        }
    }
}

/// Each element mapped to the statements that place it: ats first, then offsets, then betweens, each in input order.
fn statements_by_element(relations: &[Relation]) -> HashMap<&str, Vec<Statement>> {
    let mut statements_by_element: HashMap<&str, Vec<Statement>> = HashMap::new();
    for (index, relation) in relations.iter().enumerate() {
        let statement = Statement { id: index + 1, relation: relation.clone() };
        statements_by_element.entry(relation.element()).or_default().push(statement);
    }
    for statements in statements_by_element.values_mut() {
        statements.sort_by_key(|statement| statement.relation.priority());
    }
    statements_by_element
}

/// `id` is the input line the relation was read from.
#[derive(Debug)]
struct Statement {
    id: usize,
    relation: Relation,
}

#[derive(Debug, Clone)]
pub(crate) enum Relation {
    At { element: String, x: i64, y: i64 },
    Offset { element: String, x: i64, y: i64, from: String },
    Between { element: String, first: String, second: String },
}

impl Relation {
    fn element(&self) -> &str {
        match self {
            Relation::At { element, .. } | Relation::Offset { element, .. } | Relation::Between { element, .. } => {
                element
            }
        }
    }

    fn priority(&self) -> u8 {
        match self {
            Relation::At { .. } => 0,
            Relation::Offset { .. } => 1,
            Relation::Between { .. } => 2,
        }
    }
}

impl FromStr for Relation {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = AT_PATTERN.captures(text) {
            Ok(Relation::At {
                element: captures[1].to_string(),
                x: parse_value(&captures[2])?,
                y: parse_value(&captures[3])?,
            })
        } else if let Some(captures) = OFFSET_PATTERN.captures(text) {
            Ok(Relation::Offset {
                element: captures[1].to_string(),
                x: parse_value(&captures[2])?,
                y: parse_value(&captures[3])?,
                from: captures[4].to_string(),
            })
        } else if let Some(captures) = BETWEEN_PATTERN.captures(text) {
            Ok(Relation::Between {
                element: captures[1].to_string(),
                first: captures[2].to_string(),
                second: captures[3].to_string(),
            })
        } else {
            Err(format!("unknown statement: {text:?}"))
        }
    }
}

fn parse_value(text: &str) -> Result<i64, String> {
    text.parse()
        .map_err(|error| format!("cannot parse {text:?}: {error}"))
}
