use std::collections::HashMap;

use common::{DefaultArgs, Pos, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};
use z3::{
    Solver,
    ast::{Int, Real},
};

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
    values: Vec<(String, Position)>,
}

#[instrument(skip_all, ret, level = Level::DEBUG)]
fn solve(target: &str, values: &mut Vec<(String, Position)>) -> (i64, i64) {
    let current_position = values.iter().find(|(t, _)| t == target).unwrap().1.clone();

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
    for i in (0..values.len()).rev() {
        if values[i].0 == target {
            values.remove(i);
        }
    }
    values.push((
        target.to_owned(),
        Position::Exact {
            x: exact_val.0,
            y: exact_val.1,
        },
    ));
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
    fn part2(&self, input: &Input) -> i64 {
        // Ugh, it's a Z3 kinda day :-(
        // Define a Z3 int const for both x and y for each entry
        let mut const_map = HashMap::new();
        let solver = Solver::new();
        for (target, position) in input.values.iter() {
            let target_x = target.clone() + "_x";
            let target_y = target.clone() + "_y";
            if !const_map.contains_key(&target_x) {
                const_map.insert(target_x.to_string(), Real::fresh_const(&target_x));
                const_map.insert(target_y.to_string(), Real::fresh_const(&target_y));
            }

            match position {
                Position::Between { a, b } => {
                    let a_x = a.clone() + "_x";
                    let a_y = a.clone() + "_y";
                    let b_x = b.clone() + "_x";
                    let b_y = b.clone() + "_y";
                    if !const_map.contains_key(&a_x) {
                        const_map.insert(a_x.to_string(), Real::fresh_const(&a_x));
                        const_map.insert(a_y.to_string(), Real::fresh_const(&a_y));
                    }
                    if !const_map.contains_key(&b_x) {
                        const_map.insert(b_x.to_string(), Real::fresh_const(&b_x));
                        const_map.insert(b_y.to_string(), Real::fresh_const(&b_y));
                    }
                    solver.assert(
                        (const_map.get(&target_x).unwrap() - const_map.get(&a_x).unwrap())
                            .eq(const_map.get(&b_x).unwrap() - const_map.get(&target_x).unwrap()),
                    );
                    solver.assert(
                        (const_map.get(&target_y).unwrap() - const_map.get(&a_y).unwrap())
                            .eq(const_map.get(&b_y).unwrap() - const_map.get(&target_y).unwrap()),
                    );
                }
                Position::Exact { x, y } => {
                    solver.assert(
                        const_map
                            .get(&target_x)
                            .unwrap()
                            .eq(Real::from_rational(*x, 1)),
                    );
                    solver.assert(
                        const_map
                            .get(&target_y)
                            .unwrap()
                            .eq(Real::from_rational(*y, 1)),
                    );
                }
                Position::Relative {
                    from,
                    x_delta,
                    y_delta,
                } => {
                    let from_x = from.to_string() + "_x";
                    let from_y = from.to_string() + "_y";
                    if !const_map.contains_key(&from_x) {
                        const_map.insert(from_x.to_string(), Real::fresh_const(&from_x));
                        const_map.insert(from_y.to_string(), Real::fresh_const(&from_y));
                    }
                    solver.assert(
                        const_map
                            .get(&target_x)
                            .unwrap()
                            .eq(const_map.get(&from_x).unwrap() + Real::from_rational(*x_delta, 1)),
                    );
                    solver.assert(
                        const_map
                            .get(&target_y)
                            .unwrap()
                            .eq(const_map.get(&from_y).unwrap() + Real::from_rational(*y_delta, 1)),
                    );
                }
            }
        }

        solver.check();
        let model = solver.get_model().unwrap();
        let x = model
            .eval(const_map.get("X_x").unwrap(), true)
            .unwrap()
            .as_rational()
            .unwrap()
            .0;
        let y = model
            .eval(const_map.get("X_y").unwrap(), true)
            .unwrap()
            .as_rational()
            .unwrap()
            .0;

        println!("{},{}", x, y);
        x + y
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
