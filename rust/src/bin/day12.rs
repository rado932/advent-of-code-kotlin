use advent_of_code::{read_input, time};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::iter::successors;

const INPUT_PREFIX: &str = "day12";
const ROOT_ROOM: char = 'T';
const OPEN: char = '.';
const EXPANSIONS: usize = 8;
const UNREACHED: u64 = u64::MAX;
const SIDES: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

type Graph = Vec<Vec<(usize, u64)>>;
type Borders = HashMap<char, Border>;

fn main() {
    let test_input: Vec<String> = read_input(&format!("{INPUT_PREFIX}_test"));
    let input: Vec<String> = read_input(INPUT_PREFIX);

    assert_eq!(part1(&test_input), 19472200, "part 1 failed");
    time(|| part1(&input));
}

fn part1(input: &[String]) -> u64 {
    fewest_steps_after(&parse_rooms(input), EXPANSIONS).expect("no way through the workshop")
}

/// Zero expansions of the root room is depth 1: its template of rooms, each drawn as its wall shape.
fn fewest_steps_after(rooms: &HashMap<char, Room>, expansions: usize) -> Option<u64> {
    let borders = borders_by_depth(rooms).nth(expansions + 1)?;
    fewest_steps_left_to_right(&borders[&ROOT_ROOM])
}

fn fewest_steps_left_to_right(border: &Border) -> Option<u64> {
    let source = border.ports.len();
    let mut graph: Graph = vec![Vec::new(); source + 1];
    for &(from, to, cost) in &border.edges {
        graph[from].push((to, cost));
    }
    for position in border.positions_on(Side::Left) {
        graph[source].push((position, 0));
    }
    let distance = shortest_distances(&graph, source);
    border
        .positions_on(Side::Right)
        .map(|position| distance[position])
        .filter(|&steps| steps != UNREACHED)
        .min()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// A door on the outer wall of a room. `index` counts the doors along that wall as if every one of them were kept.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Port {
    side: Side,
    index: usize,
}

struct Room {
    template: Vec<Vec<char>>,
    shape: Vec<Vec<char>>,
}

/// A room, or an expanded room, seen as a closed system: only the doors that reach another outer door are kept.
struct Border {
    ports_per_side: usize,
    ports: Vec<Port>,
    /// Shortest distance between every pair of kept doors, in both directions, as positions in `ports`.
    edges: Vec<(usize, usize, u64)>,
}

impl Border {
    fn position_of(&self, port: Port) -> Option<usize> {
        self.ports.iter().position(|&candidate| candidate == port)
    }

    fn positions_on(&self, side: Side) -> impl Iterator<Item = usize> + '_ {
        (0..self.ports.len()).filter(move |&position| self.ports[position].side == side)
    }
}

/// Where the children of an expanded room sit in the graph that stitches them together.
struct Layout {
    rooms_per_side: usize,
    child_ports_per_side: usize,
    first_node_of_room: Vec<usize>,
    node_count: usize,
}

impl Layout {
    fn new(template: &[Vec<char>], children: &Borders) -> Layout {
        let mut node_count = 0;
        let first_node_of_room = template
            .iter()
            .flatten()
            .map(|name| {
                let first_node = node_count;
                node_count += children[name].ports.len();
                first_node
            })
            .collect();
        Layout {
            rooms_per_side: template.len(),
            child_ports_per_side: children[&template[0][0]].ports_per_side,
            first_node_of_room,
            node_count,
        }
    }

    fn node(&self, room_row: usize, room_column: usize, port_position: usize) -> usize {
        self.first_node_of_room[room_row * self.rooms_per_side + room_column] + port_position
    }
}

fn parse_rooms(lines: &[String]) -> HashMap<char, Room> {
    let sections: Vec<&[String]> = lines
        .split(|line| line.is_empty())
        .filter(|section| !section.is_empty())
        .collect();
    sections
        .chunks(3)
        .map(|room_sections| {
            let name = room_sections[0][0].split('"').nth(1).and_then(|name| name.chars().next());
            let room = Room {
                template: parse_block(room_sections[1]),
                shape: parse_block(room_sections[2]),
            };
            (name.expect("room without a name"), room)
        })
        .collect()
}

fn borders_by_depth(rooms: &HashMap<char, Room>) -> impl Iterator<Item = Borders> + '_ {
    successors(Some(leaf_borders(rooms)), |shallower| {
        Some(composite_borders(rooms, shallower))
    })
}

fn leaf_borders(rooms: &HashMap<char, Room>) -> Borders {
    rooms
        .iter()
        .map(|(&name, room)| (name, leaf_border(&room.shape)))
        .collect()
}

fn leaf_border(shape: &[Vec<char>]) -> Border {
    let doors: Vec<(usize, Port)> = door_nodes(shape)
        .into_iter()
        .zip(SIDES)
        .map(|(node, side)| (node, Port { side, index: 0 }))
        .collect();
    summarize_closed_system(&shape_graph(shape), &doors, 1)
}

fn composite_borders(rooms: &HashMap<char, Room>, shallower: &Borders) -> Borders {
    rooms
        .iter()
        .map(|(&name, room)| (name, compose(&room.template, shallower)))
        .collect()
}

fn compose(template: &[Vec<char>], children: &Borders) -> Border {
    let layout = Layout::new(template, children);
    let ports_per_side = layout.rooms_per_side * layout.child_ports_per_side;
    summarize_closed_system(
        &stitch(&layout, template, children),
        &outer_ports(&layout, template, children),
        ports_per_side,
    )
}

fn stitch(layout: &Layout, template: &[Vec<char>], children: &Borders) -> Graph {
    let mut graph: Graph = vec![Vec::new(); layout.node_count];
    for room_row in 0..layout.rooms_per_side {
        for room_column in 0..layout.rooms_per_side {
            let child = &children[&template[room_row][room_column]];
            for &(from, to, cost) in &child.edges {
                let from_node = layout.node(room_row, room_column, from);
                let to_node = layout.node(room_row, room_column, to);
                graph[from_node].push((to_node, cost));
            }
            connect_neighbours(&mut graph, layout, template, children, (room_row, room_column));
        }
    }
    graph
}

/// Facing doors of neighbouring rooms line up index by index, and stepping from one into the other takes one step.
fn connect_neighbours(
    graph: &mut Graph,
    layout: &Layout,
    template: &[Vec<char>],
    children: &Borders,
    (room_row, room_column): (usize, usize),
) {
    let child = &children[&template[room_row][room_column]];
    for (row_step, column_step, leaving, entering) in [(0, 1, Side::Right, Side::Left), (1, 0, Side::Bottom, Side::Top)] {
        let (next_row, next_column) = (room_row + row_step, room_column + column_step);
        if next_row >= layout.rooms_per_side || next_column >= layout.rooms_per_side {
            continue;
        }
        let next_child = &children[&template[next_row][next_column]];
        for position in child.positions_on(leaving) {
            let facing_door = Port { side: entering, index: child.ports[position].index };
            if let Some(next_position) = next_child.position_of(facing_door) {
                let from = layout.node(room_row, room_column, position);
                let to = layout.node(next_row, next_column, next_position);
                connect(graph, from, to, 1);
            }
        }
    }
}

fn outer_ports(layout: &Layout, template: &[Vec<char>], children: &Borders) -> Vec<(usize, Port)> {
    let last = layout.rooms_per_side - 1;
    let mut outer_ports = Vec::new();
    for room_row in 0..layout.rooms_per_side {
        for room_column in 0..layout.rooms_per_side {
            let child = &children[&template[room_row][room_column]];
            for (position, port) in child.ports.iter().enumerate() {
                let (is_on_outer_wall, room_along_wall) = match port.side {
                    Side::Left => (room_column == 0, room_row),
                    Side::Right => (room_column == last, room_row),
                    Side::Top => (room_row == 0, room_column),
                    Side::Bottom => (room_row == last, room_column),
                };
                if is_on_outer_wall {
                    let index = room_along_wall * layout.child_ports_per_side + port.index;
                    outer_ports.push((
                        layout.node(room_row, room_column, position),
                        Port { side: port.side, index },
                    ));
                }
            }
        }
    }
    outer_ports
}

/// Walks from every outer door to the others inside the closed system and drops the doors that reach none.
fn summarize_closed_system(graph: &Graph, outer_ports: &[(usize, Port)], ports_per_side: usize) -> Border {
    let mut reached_pairs: Vec<(usize, usize, u64)> = Vec::new();
    for (source_slot, &(source_node, _)) in outer_ports.iter().enumerate() {
        let distance = shortest_distances(graph, source_node);
        for (target_slot, &(target_node, _)) in outer_ports.iter().enumerate() {
            if target_slot != source_slot && distance[target_node] != UNREACHED {
                reached_pairs.push((source_slot, target_slot, distance[target_node]));
            }
        }
    }
    let mut kept_slots: Vec<usize> = reached_pairs.iter().map(|&(source_slot, _, _)| source_slot).collect();
    kept_slots.dedup();
    let position_of_slot: HashMap<usize, usize> = kept_slots
        .iter()
        .enumerate()
        .map(|(position, &slot)| (slot, position))
        .collect();
    Border {
        ports_per_side,
        ports: kept_slots.iter().map(|&slot| outer_ports[slot].1).collect(),
        edges: reached_pairs
            .iter()
            .map(|&(source_slot, target_slot, cost)| (position_of_slot[&source_slot], position_of_slot[&target_slot], cost))
            .collect(),
    }
}

fn shortest_distances(graph: &Graph, source: usize) -> Vec<u64> {
    let mut distance = vec![UNREACHED; graph.len()];
    let mut queue = BinaryHeap::from([Reverse((0u64, source))]);
    distance[source] = 0;
    while let Some(Reverse((settled_distance, node))) = queue.pop() {
        if settled_distance > distance[node] {
            continue;
        }
        for &(next, cost) in &graph[node] {
            let candidate = settled_distance + cost;
            if candidate < distance[next] {
                distance[next] = candidate;
                queue.push(Reverse((candidate, next)));
            }
        }
    }
    distance
}

fn shape_graph(shape: &[Vec<char>]) -> Graph {
    let size = shape.len();
    let mut graph: Graph = vec![Vec::new(); size * size];
    for row in 0..size {
        for column in 0..size {
            if shape[row][column] != OPEN {
                continue;
            }
            let node = row * size + column;
            if column + 1 < size && shape[row][column + 1] == OPEN {
                connect(&mut graph, node, node + 1, 1);
            }
            if row + 1 < size && shape[row + 1][column] == OPEN {
                connect(&mut graph, node, node + size, 1);
            }
        }
    }
    graph
}

fn door_nodes(shape: &[Vec<char>]) -> [usize; 4] {
    let size = shape.len();
    let last = size - 1;
    let door = |wall_cell: &dyn Fn(usize) -> (usize, usize)| {
        let along_wall = (0..size)
            .find(|&position| {
                let (row, column) = wall_cell(position);
                shape[row][column] == OPEN
            })
            .expect("wall without a door");
        assert_eq!(along_wall, size / 2, "doors must sit mid-wall so neighbouring rooms line up");
        let (row, column) = wall_cell(along_wall);
        row * size + column
    };
    [
        door(&|row| (row, 0)),
        door(&|row| (row, last)),
        door(&|column| (0, column)),
        door(&|column| (last, column)),
    ]
}

fn connect(graph: &mut Graph, first: usize, second: usize, cost: u64) {
    graph[first].push((second, cost));
    graph[second].push((first, cost));
}

fn parse_block(lines: &[String]) -> Vec<Vec<char>> {
    lines.iter().map(|line| line.chars().collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_without_expansion_takes_forty_steps() {
        assert_eq!(fewest_steps_after(&example_rooms(), 0), Some(40));
    }

    #[test]
    fn composing_borders_matches_walking_the_flat_map() {
        let rooms = example_rooms();
        for expansions in 0..=2 {
            assert_eq!(
                fewest_steps_after(&rooms, expansions),
                fewest_steps_on_flat_map(&rooms, expansions),
                "after {expansions} expansions"
            );
        }
    }

    #[test]
    #[ignore = "exploration, run with --nocapture"]
    fn growth_of_the_example_borders() {
        report_growth(&example_rooms(), 9);
    }

    #[test]
    #[ignore = "exploration, run with --nocapture"]
    fn growth_of_the_real_borders() {
        report_growth(&parse_rooms(&read_input::<String>(INPUT_PREFIX)), 10);
    }

    fn report_growth(rooms: &HashMap<char, Room>, depth: usize) {
        for (level, borders) in borders_by_depth(rooms).take(depth + 1).enumerate() {
            let root = &borders[&ROOT_ROOM];
            let most_kept_ports = borders.values().map(|border| border.ports.len()).max();
            println!(
                "depth {level}: {} ports per side, root keeps {} ports and {} edges, most kept by any room {:?}, left to right {:?}",
                root.ports_per_side,
                root.ports.len(),
                root.edges.len(),
                most_kept_ports,
                fewest_steps_left_to_right(root),
            );
        }
    }

    fn example_rooms() -> HashMap<char, Room> {
        parse_rooms(&read_input::<String>(&format!("{INPUT_PREFIX}_test")))
    }

    fn fewest_steps_on_flat_map(rooms: &HashMap<char, Room>, expansions: usize) -> Option<u64> {
        let mut room_grid = rooms[&ROOT_ROOM].template.clone();
        for _ in 0..expansions {
            room_grid = magnify(rooms, &room_grid, |room| &room.template);
        }
        let map = magnify(rooms, &room_grid, |room| &room.shape);
        let size = map.len();
        let mut graph = shape_graph(&map);
        let source = graph.len();
        graph.push((0..size).filter(|&row| map[row][0] == OPEN).map(|row| (row * size, 0)).collect());
        let distance = shortest_distances(&graph, source);
        (0..size)
            .map(|row| distance[row * size + size - 1])
            .filter(|&steps| steps != UNREACHED)
            .min()
    }

    fn magnify(
        rooms: &HashMap<char, Room>,
        room_grid: &[Vec<char>],
        pick: fn(&Room) -> &Vec<Vec<char>>,
    ) -> Vec<Vec<char>> {
        let room_size = rooms[&ROOT_ROOM].template.len();
        (0..room_grid.len() * room_size)
            .map(|row| {
                (0..room_grid.len() * room_size)
                    .map(|column| {
                        let room = &rooms[&room_grid[row / room_size][column / room_size]];
                        pick(room)[row % room_size][column % room_size]
                    })
                    .collect()
            })
            .collect()
    }
}
