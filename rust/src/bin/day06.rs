use advent_of_code::{parse_or_panic, read_input, time};
use std::collections::{HashMap, HashSet};

const INPUT_PREFIX: &str = "day06";

fn main() {
    let test_input = read_input(&format!("{INPUT_PREFIX}_test"));
    let input = read_input(INPUT_PREFIX);

    let test_answer_part1 = part1(&test_input);
    assert_eq!(test_answer_part1, 6, "part 1 failed");
    time(|| part1(&input));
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
