use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

use common::{DefaultArgs, Direction, Grid, Pos, Solution};
use indicatif::ProgressBar;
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

fn get_shortest_path_parallel(grid: &Grid<char>, robots: &Vec<Pos>) -> i64 {
    let shelters = grid
        .iter_positions()
        .filter(|(_, c)| **c == 'S')
        .map(|(pos, _)| pos)
        .collect_vec();
    let mut seen_states = HashSet::new();
    let mut states = BinaryHeap::new();
    states.push(Reverse((0, 0, robots.clone())));

    // A simple search is too inefficient so we need an A*

    while let Some(Reverse((_, steps, positions))) = states.pop() {
        debug!(
            "{} processed, {} remaining",
            seen_states.len(),
            states.len()
        );
        if !seen_states.insert(positions.clone()) {
            continue;
        }

        let mut all_in_shelter = true;
        for robot in positions.iter() {
            if *grid.get(*robot).unwrap() != 'S' {
                all_in_shelter = false;
                break;
            }
        }
        if all_in_shelter {
            return steps;
        }

        for direction in [
            Direction::Down,
            Direction::Left,
            Direction::Right,
            Direction::Up,
        ] {
            let new_positions = positions
                .iter()
                .map(|pos| {
                    let new_pos = pos.step(direction);
                    if *grid.get(new_pos).unwrap() == '#' {
                        *pos
                    } else {
                        new_pos
                    }
                })
                .collect_vec();
            let new_lowest_possible_cost = new_positions
                .iter()
                .zip(&shelters)
                .map(|(pos, dest)| steps + 1 + pos.manhattan_distance(*dest))
                .max()
                .unwrap();
            states.push(Reverse((
                new_lowest_possible_cost,
                steps + 1,
                new_positions,
            )));
        }
    }

    panic!("No states remain");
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
    fn part2(&self, input: &Input) -> i64 {
        // Basically the same and completely expected

        let mut total = 1;
        for maze in input.values.iter() {
            let robots = maze
                .iter_positions()
                .filter(|(_, c)| **c == '@')
                .map(|(pos, _)| pos)
                .collect_vec();

            let maze_value = get_shortest_path_parallel(&maze, &robots);

            total *= maze_value;
        }

        total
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
