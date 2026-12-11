use std::collections::{HashSet, VecDeque};

use common::{DefaultArgs, Grid, Pos, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<Grid<char>>,
}

fn get_shortest_path(grid: &Grid<char>, start_pos: Pos) -> i64 {
    let mut seen_states = HashSet::new();
    let mut states = VecDeque::new();
    states.push_back((0, start_pos));

    while let Some((steps, pos)) = states.pop_front() {
        if !seen_states.insert(pos) {
            continue;
        }

        if !grid.in_bounds(pos) {
            continue;
        }
        let cell = grid.get(pos).unwrap();
        if *cell == 'S' {
            return steps;
        }

        if *cell == '#' {
            continue;
        }

        for neighbor in pos.neighbors4().into_iter() {
            states.push_back((steps + 1, neighbor));
        }
    }

    0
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
        Input {
            values: input
                .split("\n\n")
                .map(|maze| Grid::from_char_str(maze))
                .collect_vec(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        // Every maze is well partitioned so we can just process the robots one at a time
        // First find the robots
        let mut total = 1;
        for maze in input.values.iter() {
            let robots = maze
                .iter_positions()
                .filter(|(_, c)| **c == '@')
                .map(|(pos, _)| pos)
                .collect_vec();

            let maze_value: i64 = robots
                .iter()
                .map(|start_pos| get_shortest_path(&maze, *start_pos))
                .sum();

            total *= maze_value;
        }

        total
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
