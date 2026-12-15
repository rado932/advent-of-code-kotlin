#[allow(dead_code)]
#[path = "day07.rs"]
mod day07;

use advent_of_code::{read_input, time};
use day07::Relation;
use std::collections::HashMap;

const INPUT_PREFIX: &str = "day07";
const EPSILON: f64 = 1e-9;
const TOLERANCE: f64 = 1e-6;

type Position = [f64; 2];

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let input = read_input(INPUT_PREFIX);

    assert_eq!(solve(&test_input, "SHOVEL"), (10185, 13797), "equation solver failed");
    for target in ["SHOVEL", "X"] {
        time(|| {
            let (x, y) = solve(&input, target);
            format!("{x},{y}")
        });
    }
}

/// Solves every statement at once as a linear system, so elements no single statement pins down are still found.
fn solve(relations: &[Relation], target: &str) -> (i64, i64) {
    let equations: Vec<Equation> = relations.iter().map(equation).collect();
    let columns = element_columns(&equations);
    let mut rows: Vec<Row> = equations.iter().map(|equation| row(equation, &columns)).collect();
    let pivot_columns = reduce(&mut rows, columns.len());
    assert_consistent(&rows[pivot_columns.len()..]);
    let positions = determined_positions(&rows, &pivot_columns, columns.len());
    verify(&equations, &columns, &positions);
    let [x, y] = positions[columns[target]].unwrap_or_else(|| panic!("{target} is not determined by the statements"));
    (whole(x), whole(y))
}

/// A relation as `sum(coefficient × position) = constant`, e.g. a between is `2E − A − B = 0`.
struct Equation<'a> {
    terms: Vec<(&'a str, f64)>,
    constant: Position,
}

/// An equation over every element column, as worked on during elimination.
#[derive(Clone)]
struct Row {
    coefficients: Vec<f64>,
    constant: Position,
}

fn equation(relation: &Relation) -> Equation<'_> {
    let (terms, constant) = match relation {
        Relation::At { element, x, y } => (vec![(element.as_str(), 1.0)], [*x as f64, *y as f64]),
        Relation::Offset { element, x, y, from } => {
            (vec![(element.as_str(), 1.0), (from.as_str(), -1.0)], [*x as f64, *y as f64])
        }
        Relation::Between { element, first, second } => {
            (vec![(element.as_str(), 2.0), (first.as_str(), -1.0), (second.as_str(), -1.0)], [0.0, 0.0])
        }
    };
    Equation { terms, constant }
}

fn element_columns<'a>(equations: &[Equation<'a>]) -> HashMap<&'a str, usize> {
    let mut columns = HashMap::new();
    for (element, _) in equations.iter().flat_map(|equation| &equation.terms) {
        let next_column = columns.len();
        columns.entry(*element).or_insert(next_column);
    }
    columns
}

fn row(equation: &Equation, columns: &HashMap<&str, usize>) -> Row {
    let mut coefficients = vec![0.0; columns.len()];
    for (element, coefficient) in &equation.terms {
        coefficients[columns[element]] += coefficient;
    }
    Row { coefficients, constant: equation.constant }
}

/// Gauss-Jordan elimination with partial pivoting; returns the pivot columns, the n-th one held by row n.
fn reduce(rows: &mut [Row], column_count: usize) -> Vec<usize> {
    let mut pivot_columns = Vec::new();
    for column in 0..column_count {
        let pivot_row = pivot_columns.len();
        let Some((offset, magnitude)) = largest_in_column(&rows[pivot_row..], column) else {
            break;
        };
        if magnitude < EPSILON {
            continue;
        }
        rows.swap(pivot_row, pivot_row + offset);
        normalise(&mut rows[pivot_row], column);
        eliminate(rows, pivot_row, column);
        pivot_columns.push(column);
    }
    pivot_columns
}

fn largest_in_column(rows: &[Row], column: usize) -> Option<(usize, f64)> {
    rows.iter()
        .map(|row| row.coefficients[column].abs())
        .enumerate()
        .max_by(|(_, first), (_, second)| first.total_cmp(second))
}

fn normalise(row: &mut Row, column: usize) {
    let divisor = row.coefficients[column];
    row.coefficients.iter_mut().for_each(|coefficient| *coefficient /= divisor);
    row.constant.iter_mut().for_each(|constant| *constant /= divisor);
}

/// Clears `column` from every other row; the pivot row is zero left of `column`, so only the rest is touched.
fn eliminate(rows: &mut [Row], pivot_row: usize, column: usize) {
    let pivot = rows[pivot_row].clone();
    for (index, row) in rows.iter_mut().enumerate() {
        let factor = row.coefficients[column];
        if index == pivot_row || factor.abs() < EPSILON {
            continue;
        }
        for (coefficient, pivot_coefficient) in row.coefficients[column..].iter_mut().zip(&pivot.coefficients[column..]) {
            *coefficient -= factor * pivot_coefficient;
        }
        for (constant, pivot_constant) in row.constant.iter_mut().zip(pivot.constant) {
            *constant -= factor * pivot_constant;
        }
    }
}

/// Rows left without a pivot read `0 = constant`, so a nonzero constant means the statements contradict each other.
fn assert_consistent(leftover_rows: &[Row]) {
    for row in leftover_rows {
        assert!(close(row.constant, [0.0, 0.0]), "the statements contradict each other: 0 = {:?}", row.constant);
    }
}

/// A pivot row fixes its element when no free element is left in it; some land on halves.
fn determined_positions(rows: &[Row], pivot_columns: &[usize], column_count: usize) -> Vec<Option<Position>> {
    let mut positions = vec![None; column_count];
    for (row, &column) in rows.iter().zip(pivot_columns) {
        let only_pivot_left = row
            .coefficients
            .iter()
            .enumerate()
            .all(|(other, coefficient)| other == column || coefficient.abs() < EPSILON);
        if only_pivot_left {
            positions[column] = Some(row.constant);
        }
    }
    positions
}

/// Every statement whose elements are all determined must hold.
fn verify(equations: &[Equation], columns: &HashMap<&str, usize>, positions: &[Option<Position>]) {
    for equation in equations {
        let sum = equation.terms.iter().try_fold([0.0, 0.0], |[sum_x, sum_y], (element, coefficient)| {
            let [x, y] = positions[columns[element]]?;
            Some([sum_x + coefficient * x, sum_y + coefficient * y])
        });
        if let Some(sum) = sum {
            assert!(close(sum, equation.constant), "a statement does not hold: {:?}", equation.terms);
        }
    }
}

fn whole(value: f64) -> i64 {
    let rounded = value.round();
    assert!((value - rounded).abs() < TOLERANCE, "{value} is not a whole position");
    rounded as i64
}

fn close(first: Position, second: Position) -> bool {
    first.iter().zip(second).all(|(first, second)| (first - second).abs() < TOLERANCE)
}
