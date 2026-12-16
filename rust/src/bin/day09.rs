use advent_of_code::{read_grid, time};
use std::collections::{HashMap, HashSet};

const INPUT_PREFIX: &str = "day09";

fn main() {
    let mut test_map = MainBoard::read(&format!("{INPUT_PREFIX}_test"));
    let mut map = MainBoard::read(INPUT_PREFIX);

    assert_eq!(part1(&mut test_map), 1853455, "part 1 failed");
    time(|| part1(&mut map));

    assert_eq!(part2(&mut test_map), 2663193, "part 2 failed");
    time(|| part2(&mut MainBoard::read(INPUT_PREFIX)));
}

fn part1(map: &mut MainBoard) -> i64 {
    repair(map, false);
    // map.debug();
    map.print()
}

fn part2(map: &mut MainBoard) -> i64 {
    repair(map, true);
    map.print()
}

fn repair(map: &mut MainBoard, prevent_early_loops: bool) {
    loop {
        let mut updated = 0;
        let elements_to_check: Vec<(usize, usize)> = map.damaged.iter().copied().collect();
        for (x,y) in elements_to_check {
            let neighbours_allowing_connections: HashMap<TracePosition, ConnectionType> = map.neighbours(x, y)
                .into_iter()
                .filter(|&(pos, _)| !(prevent_early_loops && map.closes_loop_early(x, y, pos)))
                .filter_map(|(pos, nb)| {
                    let connection_type = nb.allows_connection(pos.reversed())?;
                    Some((pos, connection_type))
                })
                .collect();

            let must_connections: Vec<TracePosition> = neighbours_allowing_connections
                .iter()
                .filter(|(_, connection_type)| **connection_type == ConnectionType::Must)
                .map(|(pos, _)| *pos)
                .collect();

            let all_connections: Vec<TracePosition> = neighbours_allowing_connections.keys().copied().collect();
            let positions = if must_connections.len() == 2 { &must_connections } else { &all_connections };

            if positions.len() == 2 {
                let new_trace = MainBoardTraces::from_connections(positions);
                updated += 1;
                map.fix_damaged(x,y,new_trace)
            }
        }
        if updated == 0 {
            break;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MainBoardTraces {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl MainBoardTraces {
    fn is_trace(self) -> bool {
        !matches!(self, MainBoardTraces::Damaged | MainBoardTraces::Obstruction)
    }

    fn is_corner(self) -> bool {
        matches!(
            self,
            MainBoardTraces::BottomRight | MainBoardTraces::BottomLeft | MainBoardTraces::TopRight | MainBoardTraces::TopLeft
        )
    }

    fn allows_connection(self, position: TracePosition) -> Option<ConnectionType> {
        let open_side = match self {
            MainBoardTraces::Obstruction => return None,
            MainBoardTraces::Damaged => return Some(ConnectionType::Ok),
            MainBoardTraces::Vertical => matches!(position, TracePosition::Top | TracePosition::Bottom),
            MainBoardTraces::Horizontal => matches!(position, TracePosition::Left | TracePosition::Right),
            MainBoardTraces::BottomRight => matches!(position, TracePosition::Bottom | TracePosition::Right),
            MainBoardTraces::BottomLeft => matches!(position, TracePosition::Bottom | TracePosition::Left),
            MainBoardTraces::TopRight => matches!(position, TracePosition::Top | TracePosition::Right),
            MainBoardTraces::TopLeft => matches!(position, TracePosition::Top | TracePosition::Left)
        };
        open_side.then_some(ConnectionType::Must)
    }

    fn from_connections(positions: &[TracePosition]) -> MainBoardTraces {
        assert!(
            positions.len() == 2 && positions[0] != positions[1],
            "expected two different sides, got {positions:?}"
        );
        [
            MainBoardTraces::Vertical,
            MainBoardTraces::Horizontal,
            MainBoardTraces::BottomRight,
            MainBoardTraces::BottomLeft,
            MainBoardTraces::TopRight,
            MainBoardTraces::TopLeft,
        ]
        .into_iter()
        .find(|trace| positions.iter().all(|&position| trace.allows_connection(position).is_some()))
        .unwrap_or_else(|| panic!("no trace connects {positions:?}"))
    }

    fn symbol(self) -> char {
        match self {
            MainBoardTraces::Obstruction => '#',
            MainBoardTraces::Damaged => '.',
            MainBoardTraces::Vertical => '|',
            MainBoardTraces::Horizontal => '-',
            MainBoardTraces::BottomRight => 'F',
            MainBoardTraces::BottomLeft => '7',
            MainBoardTraces::TopRight => 'L',
            MainBoardTraces::TopLeft => 'J',
        }
    }

    /// Microseconds the trace takes to print.
    fn value(self) -> i64 {
        match self {
            MainBoardTraces::Vertical => 2,
            MainBoardTraces::Horizontal => 3,
            MainBoardTraces::BottomRight => 5,
            MainBoardTraces::BottomLeft => 7,
            MainBoardTraces::TopRight => 11,
            MainBoardTraces::TopLeft => 13,
            MainBoardTraces::Obstruction | MainBoardTraces::Damaged => panic!("{self:?} is not a trace and has no value"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectionType {
    Must,
    Ok,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TracePosition {
    Top,
    Right,
    Bottom,
    Left,
}

impl TracePosition {
    fn reversed(self) -> TracePosition {
        match self {
            TracePosition::Top => TracePosition::Bottom,
            TracePosition::Right => TracePosition::Left,
            TracePosition::Bottom => TracePosition::Top,
            TracePosition::Left => TracePosition::Right,
        }
    }

    /// Can be out of bounds: wrapping_sub turns 0 - 1 into usize::MAX instead of panicking, so a bounds check drops it.
    fn neighbour_of(self, x: usize, y: usize) -> (usize, usize) {
        match self {
            TracePosition::Top => (x.wrapping_sub(1), y),
            TracePosition::Bottom => (x + 1, y),
            TracePosition::Left => (x, y.wrapping_sub(1)),
            TracePosition::Right => (x, y + 1),
        }
    }
}

impl TryFrom<char> for MainBoardTraces {
    type Error = String;

    fn try_from(symbol: char) -> Result<Self, Self::Error> {
        match symbol {
            '#' => Ok(MainBoardTraces::Obstruction),
            '.' => Ok(MainBoardTraces::Damaged),
            '|' => Ok(MainBoardTraces::Vertical),
            '-' => Ok(MainBoardTraces::Horizontal),
            'F' => Ok(MainBoardTraces::BottomRight),
            '7' => Ok(MainBoardTraces::BottomLeft),
            'L' => Ok(MainBoardTraces::TopRight),
            'J' => Ok(MainBoardTraces::TopLeft),
            _ => Err(format!("not a trace: {symbol:?}")),
        }
    }
}

/// `grid[x][y]`: `x` is the line, `y` the position in it.
struct MainBoard {
    grid: Vec<Vec<MainBoardTraces>>,
    damaged: HashSet<(usize, usize)>,
    traces: HashSet<(usize, usize)>,
    corners: HashSet<(usize, usize)>,
    /// Each end of an unfinished line, mapped to the other end of the same line.
    line_ends: HashMap<(usize, usize), (usize, usize)>,
}

impl MainBoard {
    #[allow(dead_code)] // switched on by uncommenting map.debug() in part1
    fn debug(&self) {
        for line in &self.grid {
            println!("{}", line.iter().map(|trace| trace.symbol()).collect::<String>());
        }
    }

    fn read(file_name: &str) -> Self {
        let grid: Vec<Vec<MainBoardTraces>> = read_grid(file_name)
            .into_iter()
            .map(|line| {
                line.into_iter()
                    .map(|symbol| MainBoardTraces::try_from(symbol).unwrap_or_else(|error| panic!("{error}")))
                    .collect()
            })
            .collect();
        let damaged = positions_where(&grid, |trace| trace == MainBoardTraces::Damaged);
        let traces = positions_where(&grid, MainBoardTraces::is_trace);
        let corners = positions_where(&grid, MainBoardTraces::is_corner);
        let mut board = MainBoard { grid, damaged, traces, corners, line_ends: HashMap::new() };
        board.build_line_ends();
        board
    }

    // fn damaged(&self) -> &HashSet<(usize, usize)> {
    //     &self.damaged
    // }

    fn print(&self) -> i64 {
        self.traces
            .iter()
            .map(|&(x, y)| self.grid[x][y].value() * (1 + x as i64 + 1000 * y as i64))
            .sum()
    }

    // fn corners(&self) -> &HashSet<(usize, usize)> {
    //     &self.corners
    // }

    fn fix_damaged(&mut self, x: usize, y: usize, replacement: MainBoardTraces) {
        assert!(self.damaged.contains(&(x, y)), "({x}, {y}) is {:?}, not damaged", self.grid[x][y]);
        assert!(replacement.is_trace(), "cannot fix ({x}, {y}) with {replacement:?}");
        self.damaged.remove(&(x, y));
        self.traces.insert((x, y));
        if replacement.is_corner() {
            self.corners.insert((x, y));
        }
        self.grid[x][y] = replacement;

        let new_connections_to_dots: Vec<(usize, usize)> = self.neighbours(x, y)
            .into_iter()
            .filter(|&(pos, nb)| nb == MainBoardTraces::Damaged && replacement.allows_connection(pos).is_some())
            .map(|(pos, _)| pos.neighbour_of(x, y))
            .collect();
        for dot in new_connections_to_dots {
            self.connect((x, y), dot);
        }
    }

    /// The in-bounds positions above, below, left and right of `grid[x][y]`; no diagonals.
    fn neighbours(&self, x: usize, y: usize) -> HashMap<TracePosition, MainBoardTraces> {
        [TracePosition::Top, TracePosition::Bottom, TracePosition::Left, TracePosition::Right]
            .into_iter()
            .map(|pos| (pos, pos.neighbour_of(x, y)))
            .filter(|&(_, (x, y))| x < self.grid.len() && y < self.grid[x].len())
            .map(|(pos, (x, y))| (pos, self.grid[x][y]))
            .collect()
    }

    /// Connecting `(x, y)` to its neighbour on `side` would close a loop before every cell is part of it.
    fn closes_loop_early(&self, x: usize, y: usize, side: TracePosition) -> bool {
        self.line_ends.get(&(x, y)) == Some(&side.neighbour_of(x, y)) && !self.only_one_line_left()
    }

    fn only_one_line_left(&self) -> bool {
        self.line_ends.len() == 2 && self.damaged.iter().all(|&(x, y)| self.has_must_neighbour(x, y))
    }

    fn has_must_neighbour(&self, x: usize, y: usize) -> bool {
        self.neighbours(x, y)
            .into_iter()
            .any(|(pos, nb)| nb.allows_connection(pos.reversed()) == Some(ConnectionType::Must))
    }

    fn build_line_ends(&mut self) {
        for i in 0..self.grid.len() {
            for j in 0..self.grid[i].len() {
                for side in [TracePosition::Right, TracePosition::Bottom] {
                    if self.is_connected(i, j, side) {
                        let neighbour = side.neighbour_of(i, j);
                        self.connect((i, j), neighbour);
                    }
                }
            }
        }
    }

    /// Both cells allow the connection, and at least one of them insists on it.
    fn is_connected(&self, x: usize, y: usize, side: TracePosition) -> bool {
        let here = self.grid[x][y].allows_connection(side);
        let there = self.neighbours(x, y).get(&side).and_then(|nb| nb.allows_connection(side.reversed()));
        matches!(
            (here, there),
            (Some(ConnectionType::Must), Some(_)) | (Some(_), Some(ConnectionType::Must))
        )
    }

    /// A cell not on any line yet counts as its own far end.
    fn connect(&mut self, a: (usize, usize), b: (usize, usize)) {
        let a_far_end = self.line_ends.remove(&a).unwrap_or(a);
        let b_far_end = self.line_ends.remove(&b).unwrap_or(b);
        self.line_ends.insert(a_far_end, b_far_end);
        self.line_ends.insert(b_far_end, a_far_end);
    }
}

fn positions_where(
    grid: &[Vec<MainBoardTraces>],
    predicate: impl Fn(MainBoardTraces) -> bool,
) -> HashSet<(usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(x, line)| line.iter().enumerate().map(move |(y, &trace)| (x, y, trace)))
        .filter(|&(_, _, trace)| predicate(trace))
        .map(|(x, y, _)| (x, y))
        .collect()
}
