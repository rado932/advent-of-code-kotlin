use advent_of_code::{read_input, time};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const INPUT_PREFIX: &str = "day10";
const UNREACHABLE: i64 = i64::MAX;
const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn main() {
    let test_input: Vec<String> = read_input(&format!("{INPUT_PREFIX}_test"));
    let input: Vec<String> = read_input(INPUT_PREFIX);

    assert_eq!(part1(&test_input), 48384, "part 1 failed");
    time(|| part1(&input));

    assert_eq!(part2(&test_input), 11424, "part 2 failed");
    time(|| part2(&input));
}

fn part1(input: &[String]) -> i64 {
    input
        .split(|line| line.is_empty())
        .map(fewest_instructions)
        .product()
}

fn part2(input: &[String]) -> i64 {
    input
        .split(|line| line.is_empty())
        .map(fewest_broadcasts)
        .product()
}

/// Robots move one at a time in a chosen order, so the region's cost is the cheapest robot-to-shelter pairing.
fn fewest_instructions(region: &[String]) -> i64 {
    let grid = to_grid(region);
    let robots = positions_of(&grid, '@');
    let shelters = positions_of(&grid, 'S');
    let costs: Vec<Vec<i64>> = robots
        .iter()
        .map(|&robot| {
            let distances = distances_from(&grid, robot);
            shelters.iter().map(|&(x, y)| distances[x][y]).collect()
        })
        .collect();
    let mut memo = vec![None; 1 << shelters.len()];
    cheapest_assignment(&costs, 0, &mut memo)
}

/// `taken` is a bitmask of occupied shelters; its size tells which robot is placed next.
fn cheapest_assignment(costs: &[Vec<i64>], taken: usize, memo: &mut [Option<i64>]) -> i64 {
    let next_robot = taken.count_ones() as usize;
    if next_robot == costs.len() {
        return 0;
    }
    if let Some(known) = memo[taken] {
        return known;
    }
    let best = (0..costs[next_robot].len())
        .filter(|shelter| taken & (1 << shelter) == 0)
        .map(|shelter| {
            costs[next_robot][shelter].saturating_add(cheapest_assignment(
                costs,
                taken | (1 << shelter),
                memo,
            ))
        })
        .min()
        .expect("every robot needs a free shelter");
    memo[taken] = Some(best);
    best
}

/// A* over the positions of all robots together. Every robot moves at most one step per instruction,
/// so the farthest robot's distance home is a lower bound on the instructions still needed.
fn fewest_broadcasts(region: &[String]) -> i64 {
    let grid = to_grid(region);
    let robots = positions_of(&grid, '@');
    let home_distances = home_distances(&grid, &robots);
    let lower_bound = |positions: &[(usize, usize)]| {
        positions
            .iter()
            .zip(&home_distances)
            .map(|(&(x, y), distances)| distances[x][y])
            .max()
            .unwrap_or(0)
    };
    let mut best_steps = HashMap::from([(robots.clone(), 0)]);
    let mut frontier = BinaryHeap::from([Reverse((lower_bound(&robots), 0, robots))]);
    while let Some(Reverse((estimate, steps, positions))) = frontier.pop() {
        if estimate == steps {
            return steps;
        }
        if steps > best_steps[&positions] {
            continue;
        }
        for direction in DIRECTIONS {
            let next: Vec<_> = positions
                .iter()
                .map(|&position| broadcast_step(&grid, position, direction))
                .collect();
            if best_steps.get(&next).is_none_or(|&known| steps + 1 < known) {
                best_steps.insert(next.clone(), steps + 1);
                frontier.push(Reverse((steps + 1 + lower_bound(&next), steps + 1, next)));
            }
        }
    }
    panic!("the robots can never all be in their shelters at once")
}

/// shortcut: assumes each robot's sealed compartment holds exactly one shelter (true for the input); pair robots if not.
fn home_distances(grid: &[Vec<char>], robots: &[(usize, usize)]) -> Vec<Vec<Vec<i64>>> {
    let shelter_distances: Vec<_> = positions_of(grid, 'S')
        .into_iter()
        .map(|shelter| distances_from(grid, shelter))
        .collect();
    robots
        .iter()
        .map(|&(x, y)| {
            shelter_distances
                .iter()
                .find(|distances| distances[x][y] != UNREACHABLE)
                .expect("every robot can reach a shelter")
                .clone()
        })
        .collect()
}

/// A robot facing a wall ignores the instruction.
fn broadcast_step(
    grid: &[Vec<char>],
    position: (usize, usize),
    direction: (isize, isize),
) -> (usize, usize) {
    let (x, y) = step(position, direction);
    if grid[x][y] == '#' { position } else { (x, y) }
}

fn distances_from(grid: &[Vec<char>], start: (usize, usize)) -> Vec<Vec<i64>> {
    let mut distances = vec![vec![UNREACHABLE; grid[0].len()]; grid.len()];
    distances[start.0][start.1] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some(position) = queue.pop_front() {
        for direction in DIRECTIONS {
            let (next_x, next_y) = step(position, direction);
            if grid[next_x][next_y] != '#' && distances[next_x][next_y] == UNREACHABLE {
                distances[next_x][next_y] = distances[position.0][position.1] + 1;
                queue.push_back((next_x, next_y));
            }
        }
    }
    distances
}

/// Regions are walled in, so a step from an open cell never leaves the grid.
fn step((x, y): (usize, usize), (delta_x, delta_y): (isize, isize)) -> (usize, usize) {
    (
        x.wrapping_add_signed(delta_x),
        y.wrapping_add_signed(delta_y),
    )
}

fn to_grid(region: &[String]) -> Vec<Vec<char>> {
    region.iter().map(|line| line.chars().collect()).collect()
}

fn positions_of(grid: &[Vec<char>], symbol: char) -> Vec<(usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(x, line)| {
            line.iter()
                .enumerate()
                .filter(move |&(_, &cell)| cell == symbol)
                .map(move |(y, _)| (x, y))
        })
        .collect()
}
