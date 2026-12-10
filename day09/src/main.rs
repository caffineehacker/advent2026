use common::{DefaultArgs, Direction, Grid, Solution};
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
        // Loop addng known connections until we complete a loop with nothing new
        let mut change_found = true;
        while change_found {
            let mut changes = vec![];

            for (position, part) in grid.iter_positions() {
                if *part != PcbPart::Unknown {
                    continue;
                }

                // Now we find valid directions.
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

                // Simple case is exactly two valid matches so we connect them
                // Next case is exactly two total matches for unknown and valid
                let directions_to_connect = if valid_directions.len() == 2 {
                    Some((valid_directions[0], valid_directions[1]))
                } else if valid_directions.len() + unknown_direction.len() == 2 {
                    Some((
                        unknown_direction[0],
                        if valid_directions.is_empty() {
                            unknown_direction[1]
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
            for (pos, part) in changes.into_iter() {
                *grid.get_mut(pos).unwrap() = part;
            }
        }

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
