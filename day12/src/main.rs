use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use common::{DefaultArgs, Direction, Grid, Pos, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Maze {
    recursive: Grid<char>,
    mundane: Grid<char>,
}

#[derive(Debug, Clone, Copy, Default)]
struct DirectionalCosts {
    up_right: Option<i64>,
    up_down: Option<i64>,
    left_up: Option<i64>,
    left_right: Option<i64>,
    left_down: Option<i64>,
    down_right: Option<i64>,
}

#[derive(Debug, Clone)]
struct Input {
    values: HashMap<String, Maze>,
}

#[instrument(skip(maze), ret, level = Level::DEBUG)]
fn get_costs(
    maze: &Grid<DirectionalCosts>,
    start_direction: Direction,
    end_direction: Direction,
) -> Option<i64> {
    // State is (cost_so_far, position, incoming direction)
    let mut states = BinaryHeap::new();
    match start_direction {
        Direction::Left => {
            states.push(Reverse((
                0,
                Pos {
                    x: 0,
                    y: maze.height / 2,
                },
                Direction::Right,
            )));
        }
        Direction::Right => {
            states.push(Reverse((
                0,
                Pos {
                    x: maze.width - 1,
                    y: maze.height / 2,
                },
                Direction::Left,
            )));
        }
        Direction::Down => {
            states.push(Reverse((
                0,
                Pos {
                    x: maze.width / 2,
                    y: maze.height - 1,
                },
                Direction::Up,
            )));
        }
        Direction::Up => {
            states.push(Reverse((
                0,
                Pos {
                    x: maze.width / 2,
                    y: 0,
                },
                Direction::Down,
            )));
        }
    }

    let target_position = match end_direction {
        Direction::Down => Pos {
            x: maze.width / 2,
            y: maze.height,
        },
        Direction::Left => Pos {
            x: -1,
            y: maze.height / 2,
        },
        Direction::Right => Pos {
            x: maze.width,
            y: maze.height / 2,
        },
        Direction::Up => Pos {
            x: maze.width / 2,
            y: -1,
        },
    };
    let mut seen_pos = HashSet::new();
    while let Some(Reverse((cost, position, facing_direction))) = states.pop() {
        //debug!(cost, ?position, ?facing_direction);
        if !maze.in_bounds(position) {
            if position == target_position {
                return Some(cost);
            }
            continue;
        }
        let cell_costs = maze.get(position).unwrap();
        if !seen_pos.insert((position, facing_direction)) {
            continue;
        }

        match facing_direction {
            Direction::Up => {
                if let Some(move_cost) = cell_costs.down_right {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Right),
                        Direction::Right,
                    )));
                }
                if let Some(move_cost) = cell_costs.left_down {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Left),
                        Direction::Left,
                    )));
                }
                if let Some(move_cost) = cell_costs.up_down {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Up),
                        Direction::Up,
                    )));
                }
            }
            Direction::Down => {
                if let Some(move_cost) = cell_costs.up_right {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Right),
                        Direction::Right,
                    )));
                }
                if let Some(move_cost) = cell_costs.left_up {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Left),
                        Direction::Left,
                    )));
                }
                if let Some(move_cost) = cell_costs.up_down {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Down),
                        Direction::Down,
                    )));
                }
            }
            Direction::Right => {
                if let Some(move_cost) = cell_costs.left_right {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Right),
                        Direction::Right,
                    )));
                }
                if let Some(move_cost) = cell_costs.left_down {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Down),
                        Direction::Down,
                    )));
                }
                if let Some(move_cost) = cell_costs.left_up {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Up),
                        Direction::Up,
                    )));
                }
            }
            Direction::Left => {
                if let Some(move_cost) = cell_costs.down_right {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Down),
                        Direction::Down,
                    )));
                }
                if let Some(move_cost) = cell_costs.left_right {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Left),
                        Direction::Left,
                    )));
                }
                if let Some(move_cost) = cell_costs.up_right {
                    states.push(Reverse((
                        cost + move_cost,
                        position.step(Direction::Up),
                        Direction::Up,
                    )));
                }
            }
        }
    }

    None
}

#[derive(Debug)]
struct Day;

impl Solution for Day {
    type Args = DefaultArgs;
    type Input = Input;
    type Part1 = i64;
    type Part2 = i64;

    fn new(_args: Self::Args) -> Self {
        Self
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn parse(&self, input: &str) -> Input {
        let mut rooms = HashMap::new();
        let mut i = 0;
        let lines = input.lines().collect_vec();

        while i < lines.len() {
            while lines[i].is_empty() {
                i += 1;
            }

            // First line is like `Room "Foo":`
            let name = lines[i]
                .split_whitespace()
                .nth(1)
                .unwrap()
                .replace("\"", "")
                .replace(":", "")
                .to_string();
            i += 1;
            while lines[i].is_empty() {
                i += 1;
            }
            let grid_lines: String = lines
                .iter()
                .skip(i)
                .take_while(|line| !line.is_empty())
                .map(|line| line.chars().collect::<String>() + "\n")
                .collect();
            let recursive = Grid::from_char_str(&grid_lines);
            i += grid_lines.lines().count();
            while lines[i].is_empty() {
                i += 1;
            }
            let grid_lines: String = lines
                .iter()
                .skip(i)
                .take_while(|line| !line.is_empty())
                .map(|line| line.chars().collect::<String>() + "\n")
                .collect();
            let mundane = Grid::from_char_str(&grid_lines);
            rooms.insert(name, Maze { recursive, mundane });
            i += grid_lines.lines().count() + 1;
        }
        Input { values: rooms }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        // The trick here is to calculate the shortest route from each side of a puzzle to each side out
        // Then that will become a set of transition costs for the next layer up
        // Repeat for each recursive
        // THen move it up a layer at a time

        // For the first mundane layer we will set the cost for each direction to 1
        let mut layer: HashMap<String, Grid<DirectionalCosts>> = input
            .values
            .iter()
            .map(|(name, maze)| {
                let mundane = &input.values.get(name).unwrap().mundane;
                let mundane_cost_map = mundane.map(|pos, cell| {
                    if *cell == '#' {
                        DirectionalCosts {
                            up_right: None,
                            up_down: None,
                            left_up: None,
                            left_right: None,
                            left_down: None,
                            down_right: None,
                        }
                    } else {
                        DirectionalCosts {
                            up_right: if mundane
                                .get(pos.step(Direction::Up))
                                .map(|c| *c != '#')
                                .unwrap_or(true)
                                && mundane
                                    .get(pos.step(Direction::Right))
                                    .map(|c| *c != '#')
                                    .unwrap_or(true)
                            {
                                Some(1)
                            } else {
                                None
                            },
                            up_down: if mundane
                                .get(pos.step(Direction::Up))
                                .map(|c| *c != '#')
                                .unwrap_or(true)
                                && mundane
                                    .get(pos.step(Direction::Down))
                                    .map(|c| *c != '#')
                                    .unwrap_or(true)
                            {
                                Some(1)
                            } else {
                                None
                            },
                            left_up: if mundane
                                .get(pos.step(Direction::Left))
                                .map(|c| *c != '#')
                                .unwrap_or(true)
                                && mundane
                                    .get(pos.step(Direction::Up))
                                    .map(|c| *c != '#')
                                    .unwrap_or(true)
                            {
                                Some(1)
                            } else {
                                None
                            },
                            left_right: if mundane
                                .get(pos.step(Direction::Left))
                                .map(|c| *c != '#')
                                .unwrap_or(true)
                                && mundane
                                    .get(pos.step(Direction::Right))
                                    .map(|c| *c != '#')
                                    .unwrap_or(true)
                            {
                                Some(1)
                            } else {
                                None
                            },
                            left_down: if mundane
                                .get(pos.step(Direction::Left))
                                .map(|c| *c != '#')
                                .unwrap_or(true)
                                && mundane
                                    .get(pos.step(Direction::Down))
                                    .map(|c| *c != '#')
                                    .unwrap_or(true)
                            {
                                Some(1)
                            } else {
                                None
                            },
                            down_right: if mundane
                                .get(pos.step(Direction::Down))
                                .map(|c| *c != '#')
                                .unwrap_or(true)
                                && mundane
                                    .get(pos.step(Direction::Right))
                                    .map(|c| *c != '#')
                                    .unwrap_or(true)
                            {
                                Some(1)
                            } else {
                                None
                            },
                        }
                    }
                });
                (name.to_string(), mundane_cost_map)
            })
            .collect();

        for _ in 0..9 {
            debug!(T = ?layer.get("T").unwrap());
            let layer_costs: HashMap<String, DirectionalCosts> = layer
                .iter()
                .map(|(name, grid)| {
                    debug!(name);
                    (
                        name.to_string(),
                        DirectionalCosts {
                            up_right: get_costs(grid, Direction::Up, Direction::Right),
                            up_down: get_costs(grid, Direction::Up, Direction::Down),
                            left_up: get_costs(grid, Direction::Left, Direction::Up),
                            left_right: get_costs(grid, Direction::Left, Direction::Right),
                            left_down: get_costs(grid, Direction::Left, Direction::Down),
                            down_right: get_costs(grid, Direction::Down, Direction::Right),
                        },
                    )
                })
                .collect();

            layer = input
                .values
                .iter()
                .map(|(name, grid)| {
                    (
                        name.to_string(),
                        grid.recursive
                            .map(|_pos, c| *layer_costs.get(&c.to_string()).unwrap()),
                    )
                })
                .collect()
        }

        let cost = get_costs(layer.get("T").unwrap(), Direction::Left, Direction::Right).unwrap();
        // Minus 1 since we're still in the grid for the answer, but out of the grid for the cost calculation
        cost - 1
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part2(&self, _input: &Input) -> i64 {
        0
    }
}

fn main() {
    common::run::<Day>(env!("CARGO_MANIFEST_DIR"));
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests.txt");

    #[test]
    fn test_part1() {
        common::test_part1(&Day, TEST_FILE);
    }

    #[test]
    fn test_part2() {
        common::test_part2(&Day, TEST_FILE);
    }
}
