use std::{
    collections::HashSet,
    hash::{Hash, Hasher},
};

use common::{DefaultArgs, Direction, Grid, Pos, Solution};
use indicatif::ProgressBar;
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum PcbPart {
    Unknown,
    Obstruction,
    Horizontal,
    Vertical,
    DownLeft,
    DownRight,
    UpLeft,
    UpRight,
}

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Grid<PcbPart>,
}

fn get_connector(dir1: Direction, dir2: Direction) -> PcbPart {
    let dirs = vec![dir1, dir2];
    if dirs.contains(&Direction::Up) {
        if dirs.contains(&Direction::Down) {
            return PcbPart::Vertical;
        }
        if dirs.contains(&Direction::Left) {
            return PcbPart::UpLeft;
        }
        if dirs.contains(&Direction::Right) {
            return PcbPart::UpRight;
        }
    } else if dirs.contains(&Direction::Down) {
        if dirs.contains(&Direction::Left) {
            return PcbPart::DownLeft;
        }
        if dirs.contains(&Direction::Right) {
            return PcbPart::DownRight;
        }
    } else if dirs.contains(&Direction::Left) && dirs.contains(&Direction::Right) {
        return PcbPart::Horizontal;
    }

    panic!("Can't find part");
}

fn score_grid(grid: &Grid<PcbPart>) -> i64 {
    // Now to calculate cost:
    // | takes 2 microseconds to print.
    // - takes 3 microseconds to print.
    // F takes 5 microseconds to print.
    // 7 takes 7 microseconds to print.
    // L takes 11 microseconds to print.
    // J takes 13 microseconds to print.
    //
    // However, these are only the base print times; to find the actual print time of a tile, you need to multiply the base print time by the tile's position factor. The position factor starts at 1; it goes up by 1 for each tile between this tile and the top edge of the board, and it goes up by 1000 for each tile between this tile and the left edge of the board.
    grid.iter_positions().map(|(pos, part)| match *part {
            PcbPart::Unknown | PcbPart::Obstruction => 0,
            PcbPart::DownLeft => 7,
            PcbPart::DownRight => 5,
            PcbPart::Horizontal => 3,
            PcbPart::UpLeft => 13,
            PcbPart::UpRight => 11,
            PcbPart::Vertical => 2,
        } * (1 + (pos.x * 1000) + pos.y)).sum()
}

fn find_possible_connections(
    position: Pos,
    grid: &Grid<PcbPart>,
) -> (Vec<Direction>, Vec<Direction>) {
    let mut valid_directions = vec![];
    let mut unknown_direction = vec![];
    if let Some(adj_part) = grid.get(position.step(Direction::Up)) {
        match adj_part {
            PcbPart::DownLeft | PcbPart::DownRight | PcbPart::Vertical => {
                valid_directions.push(Direction::Up);
            }
            PcbPart::Unknown => {
                unknown_direction.push(Direction::Up);
            }
            _ => {}
        };
    }
    if let Some(adj_part) = grid.get(position.step(Direction::Left)) {
        match adj_part {
            PcbPart::UpRight | PcbPart::DownRight | PcbPart::Horizontal => {
                valid_directions.push(Direction::Left);
            }
            PcbPart::Unknown => {
                unknown_direction.push(Direction::Left);
            }
            _ => {}
        };
    }
    if let Some(adj_part) = grid.get(position.step(Direction::Down)) {
        match adj_part {
            PcbPart::UpLeft | PcbPart::UpRight | PcbPart::Vertical => {
                valid_directions.push(Direction::Down);
            }
            PcbPart::Unknown => {
                unknown_direction.push(Direction::Down);
            }
            _ => {}
        };
    }
    if let Some(adj_part) = grid.get(position.step(Direction::Right)) {
        match adj_part {
            PcbPart::UpLeft | PcbPart::DownLeft | PcbPart::Horizontal => {
                valid_directions.push(Direction::Right);
            }
            PcbPart::Unknown => {
                unknown_direction.push(Direction::Right);
            }
            _ => {}
        };
    }
    (valid_directions, unknown_direction)
}

fn fill_known_spots(grid: &mut Grid<PcbPart>) -> Result<bool, ()> {
    let mut change_found = true;
    let mut any_change_found = false;
    while change_found {
        let mut changes = vec![];

        for (position, part) in grid.iter_positions() {
            if *part != PcbPart::Unknown {
                continue;
            }

            // Now we find valid directions.
            let (valid_directions, unknown_directions) = find_possible_connections(position, &grid);

            // Simple case is exactly two valid matches so we connect them
            // Next case is exactly two total matches for unknown and valid
            // If we have too many valid directions then that makes this an impossible state and we return an error
            // If we don't have enough possible directions (valid_directions.len() + unknown_directions.len() < 2) then that is also an error
            if valid_directions.len() > 2 || (valid_directions.len() + unknown_directions.len() < 2)
            {
                return Err(());
            }
            let directions_to_connect = if valid_directions.len() == 2 {
                Some((valid_directions[0], valid_directions[1]))
            } else if valid_directions.len() + unknown_directions.len() == 2 {
                Some((
                    unknown_directions[0],
                    if valid_directions.is_empty() {
                        unknown_directions[1]
                    } else {
                        valid_directions[0]
                    },
                ))
            } else {
                None
            };
            if directions_to_connect.is_none() {
                continue;
            }
            let directions_to_connect = directions_to_connect.unwrap();
            let new_piece = get_connector(directions_to_connect.0, directions_to_connect.1);
            changes.push((position, new_piece));
        }

        change_found = changes.len() > 0;
        any_change_found |= change_found;
        for (pos, part) in changes.into_iter() {
            *grid.get_mut(pos).unwrap() = part;
        }
    }

    Result::Ok(any_change_found)
}

fn print_grid(grid: &Grid<PcbPart>) {
    println!("========================");
    for y in 0..grid.height {
        for x in 0..grid.width {
            let part = grid.get(Pos { x, y }).unwrap();
            print!(
                "{}",
                match *part {
                    PcbPart::DownLeft => "7",
                    PcbPart::DownRight => "F",
                    PcbPart::Horizontal => "-",
                    PcbPart::Obstruction => "#",
                    PcbPart::Unknown => ".",
                    PcbPart::UpLeft => "J",
                    PcbPart::UpRight => "L",
                    PcbPart::Vertical => "|",
                }
            );
        }
        println!();
    }
    println!("========================");
}

// Returns (full_loops, partial_loops)
fn get_loop_counts(grid: &Grid<PcbPart>) -> (i64, i64) {
    // To determine if we have one chain each filled in position will find the connected neighbors and see if any existing sets already contains it.
    // If one set exists containing a neighbor then join that set
    // If two sets exist for neighbors, combine them
    // If no set exists add itself to a new set
    // We scan from left to right and top to bottom so we only need to look at the neighbor above or to the left to find the chain to join

    let mut sets: Vec<Vec<Pos>> = vec![];
    let mut complete_loops = 0;
    for (pos, part) in grid.iter_positions() {
        match *part {
            PcbPart::DownLeft | PcbPart::Horizontal => {
                sets.iter_mut()
                    .find(|s| s.contains(&pos.step(Direction::Left)))
                    .unwrap()
                    .push(pos);
            }
            PcbPart::UpRight | PcbPart::Vertical => {
                sets.iter_mut()
                    .find(|s| s.contains(&pos.step(Direction::Up)))
                    .unwrap()
                    .push(pos);
            }
            PcbPart::UpLeft => {
                let above_index = sets
                    .iter()
                    .enumerate()
                    .find(|(_, s)| s.contains(&pos.step(Direction::Up)))
                    .unwrap()
                    .0;
                let left_index = sets
                    .iter()
                    .enumerate()
                    .find(|(_, s)| s.contains(&pos.step(Direction::Left)))
                    .unwrap()
                    .0;
                if above_index == left_index {
                    sets[above_index].push(pos);
                    complete_loops += 1;
                    continue;
                }
                let (mut above_set, mut left_set) = if above_index < left_index {
                    let left_set = sets.remove(left_index);
                    let above_set = sets.remove(above_index);
                    (above_set, left_set)
                } else {
                    let above_set = sets.remove(above_index);
                    let left_set = sets.remove(left_index);
                    (above_set, left_set)
                };
                above_set.append(&mut left_set);
                above_set.push(pos);
                sets.push(above_set);
            }
            PcbPart::DownRight => {
                sets.push(vec![pos]);
            }
            PcbPart::Unknown => {
                sets.push(vec![pos]);
            }
            PcbPart::Obstruction => {}
        }
    }

    (complete_loops, sets.len() as i64)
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
            values: Grid::from_str_mapped(input, |c| match c {
                '.' => PcbPart::Unknown,
                '#' => PcbPart::Obstruction,
                '-' => PcbPart::Horizontal,
                '|' => PcbPart::Vertical,
                'J' => PcbPart::UpLeft,
                'L' => PcbPart::UpRight,
                'F' => PcbPart::DownRight,
                '7' => PcbPart::DownLeft,
                _ => panic!("Unexpected char"),
            }),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        let mut grid = input.values.clone();
        fill_known_spots(&mut grid).unwrap();

        score_grid(&grid)
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part2(&self, input: &Input) -> i64 {
        // Largely the same as part 1, but we need to do a search (choosing DFS since paths can just fail).
        // We'll first do the required moves and abort a path if there are any contradictions or issues
        // Then once out of required moves, we'll find the first unknown and place each valid piece to create states
        // Then repeat, abandoning a state if it runs into a contradiction.

        let mut states = vec![input.values.clone()];

        let progress = ProgressBar::new_spinner();
        let mut total_processed = 0;
        while let Some(mut grid) = states.pop() {
            total_processed += 1;
            progress.inc(1);
            progress.set_message(format!(
                "{} processed, {} queued",
                total_processed,
                states.len()
            ));

            if fill_known_spots(&mut grid).is_err() {
                continue;
            }

            let (full_loops, partial_loops) = get_loop_counts(&grid);
            if full_loops > 0 && partial_loops > 1 || full_loops > 1 {
                continue;
            }

            let mut found_unknown = false;
            for (next_pos, _) in grid
                .iter_positions()
                .filter(|(_, v)| **v == PcbPart::Unknown)
            {
                found_unknown = true;
                let (valid_directions, unknown_directions) =
                    find_possible_connections(next_pos, &grid);
                if valid_directions.len() == 0 {
                    continue;
                }

                for direction in unknown_directions.iter().cloned() {
                    let part = get_connector(direction, valid_directions[0]);
                    let mut new_grid = grid.clone();
                    *new_grid.get_mut(next_pos).unwrap() = part;
                    states.push(new_grid);
                }
                break;
            }

            if !found_unknown {
                print_grid(&grid);
                // We are now fully defined, but we need to determine if it is one chain
                let (full_loop_counts, partial_loop_count) = get_loop_counts(&grid);
                if full_loop_counts != 1 || partial_loop_count > 1 {
                    continue;
                }
                return score_grid(&grid);
            }
        }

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
