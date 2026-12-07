use std::collections::HashMap;

use common::{DefaultArgs, Pos, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
enum Position {
    Exact {
        x: i64,
        y: i64,
    },
    Relative {
        from: String,
        x_delta: i64,
        y_delta: i64,
    },
    Between {
        a: String,
        b: String,
    },
}

impl Position {
    fn from_string(line: &str) -> Position {
        if line.contains(" at ") {
            let (x, y) = line.split_once(" at ").unwrap().1.split_once(",").unwrap();
            Position::Exact {
                x: x.parse::<i64>().unwrap(),
                y: y.parse::<i64>().unwrap(),
            }
        } else if line.contains(" from ") {
            // G is +0,-0 from H
            let sections = line.split_ascii_whitespace().collect_vec();
            let (x, y) = sections.iter().nth(2).unwrap().split_once(",").unwrap();
            Position::Relative {
                from: (*sections.iter().nth(4).unwrap()).to_owned(),
                x_delta: x.parse::<i64>().unwrap(),
                y_delta: y.parse::<i64>().unwrap(),
            }
        } else {
            // D is between E and B
            let sections = line.split_ascii_whitespace().collect_vec();
            Position::Between {
                a: sections.iter().nth(3).unwrap().to_owned().to_owned(),
                b: sections.iter().nth(5).unwrap().to_owned().to_owned(),
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Input {
    values: HashMap<String, Position>,
}

#[instrument(skip_all, ret, level = Level::DEBUG)]
fn solve(target: &str, values: &mut HashMap<String, Position>) -> (i64, i64) {
    let current_position = values.get(target).unwrap().clone();

    let exact_val = match current_position {
        Position::Exact { x, y } => (x, y),
        Position::Between { a, b } => {
            let a_position = solve(&a, values);
            let b_position = solve(&b, values);
            (
                (a_position.0 + ((b_position.0 - a_position.0) / 2)),
                (a_position.1 + ((b_position.1 - a_position.1) / 2)),
            )
        }
        Position::Relative {
            from,
            x_delta,
            y_delta,
        } => {
            let target_position = solve(&from, values);
            (target_position.0 + x_delta, target_position.1 + y_delta)
        }
    };
    values.insert(
        target.to_owned(),
        Position::Exact {
            x: exact_val.0,
            y: exact_val.1,
        },
    );
    exact_val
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
                .lines()
                .filter(|line| !line.is_empty())
                .map(|line| {
                    (
                        line.split_once(" ").unwrap().0.to_owned(),
                        Position::from_string(line),
                    )
                })
                .collect(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        let mut values = input.values.clone();
        let position = solve("SHOVEL", &mut values);
        debug!(?values);
        println!("{},{}", position.0, position.1);
        // For tests and such we just add the dimensions
        position.0 + position.1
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
