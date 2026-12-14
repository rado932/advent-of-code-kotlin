use advent_of_code::{parse_or_panic, read_input, time};
use std::collections::{HashMap, HashSet, VecDeque};

const INPUT_PREFIX: &str = "day06";

type Point = (i32, i32);
const ORIENTATIONS: u8 = 8;

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let input = read_input(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 6, "part 1 failed");
    time(|| part1(&input));

    let test_known_points = HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
    let known_points = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    let test_answer_part2 = part2(&test_input, &test_known_points, 7);
    assert_eq!(test_answer_part2, "12,22", "part 2 failed");
    time(|| part2(&input, &known_points, 2026));
}

fn part1(input: &[String]) -> i64 {
    let mut connections = connections_by_node(input);

    while connections.len() > 1 {
        let outer_nodes: Vec<i32> = connections
            .iter()
            .filter(|(_, partners)| partners.len() < 4)
            .map(|(node, _)| *node)
            .collect();

        assert!(!outer_nodes.is_empty(), "bad input or bad script");

        remove_nodes(&mut connections, &outer_nodes);
    }

    let middle = connections.keys().next().expect("every node was removed");
    i64::from(*middle)
}

fn part2(input: &[String], known_points: &HashMap<i32, Point>, target: i32) -> String {
    let positions = grid_positions(&connections_by_node(input));
    let (x, y) = (0..ORIENTATIONS)
        .find_map(|orientation| {
            offset_fitting(known_points, &positions, orientation)
                .map(|offset| place(positions[&target], orientation, offset))
        })
        .expect("no orientation fits the known points");
    format!("{x},{y}")
}

fn connections_by_node(input: &[String]) -> HashMap<i32, HashSet<i32>> {
    let mut connections: HashMap<i32, HashSet<i32>> = HashMap::new();
    for line in input {
        let (node, partners) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("expected node-partners, got {line:?}"));
        let node = parse_or_panic(node);
        for partner in partners.split(',').map(parse_or_panic) {
            connections.entry(node).or_default().insert(partner);
            connections.entry(partner).or_default().insert(node);
        }
    }
    connections
}

fn remove_nodes(connections: &mut HashMap<i32, HashSet<i32>>, nodes_to_remove: &[i32]) {
    for node in nodes_to_remove {
        for partner in connections.remove(node).unwrap_or_default() {
            if let Some(partners) = connections.get_mut(&partner) {
                partners.remove(node);
            }
        }
    }
}

fn steps_from(connections: &HashMap<i32, HashSet<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut steps = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let next_step = steps[&node] + 1;
        for partner in &connections[&node] {
            if !steps.contains_key(partner) {
                steps.insert(*partner, next_step);
                queue.push_back(*partner);
            }
        }
    }
    steps
}

/// Row and column of every node, counted from one corner along the edge it shares with the nearest other corner.
fn grid_positions(connections: &HashMap<i32, HashSet<i32>>) -> HashMap<i32, Point> {
    let corners: Vec<i32> = connections
        .iter()
        .filter(|(_, partners)| partners.len() == 2)
        .map(|(node, _)| *node)
        .collect();
    assert_eq!(
        corners.len(),
        4,
        "expected a rectangular grid, got corners {corners:?}"
    );

    let steps_from_origin = steps_from(connections, corners[0]);
    let (edge_corner, edge_length) = corners[1..]
        .iter()
        .map(|corner| (*corner, steps_from_origin[corner]))
        .min_by_key(|(_, steps)| *steps)
        .expect("four corners were checked");
    let steps_from_edge_corner = steps_from(connections, edge_corner);

    steps_from_origin
        .iter()
        .map(|(node, from_origin)| {
            let column = (from_origin - steps_from_edge_corner[node] + edge_length) / 2;
            (*node, (from_origin - column, column))
        })
        .collect()
}

fn offset_fitting(
    known_points: &HashMap<i32, Point>,
    positions: &HashMap<i32, Point>,
    orientation: u8,
) -> Option<Point> {
    let (anchor, (anchor_x, anchor_y)) = known_points.iter().next().expect("no known points");
    let (row, column) = orient(positions[anchor], orientation);
    let offset = (anchor_x - row, anchor_y - column);
    known_points
        .iter()
        .all(|(node, real)| place(positions[node], orientation, offset) == *real)
        .then_some(offset)
}

fn place(position: Point, orientation: u8, (offset_x, offset_y): Point) -> Point {
    let (row, column) = orient(position, orientation);
    (row + offset_x, column + offset_y)
}

/// Bit 4 swaps the axes, bits 1 and 2 mirror the first and second axis: together the 8 ways to turn or flip a grid.
fn orient((row, column): Point, orientation: u8) -> Point {
    let (first, second) = if orientation & 4 == 0 {
        (row, column)
    } else {
        (column, row)
    };
    let first = if orientation & 1 == 0 { first } else { -first };
    let second = if orientation & 2 == 0 {
        second
    } else {
        -second
    };
    (first, second)
}
