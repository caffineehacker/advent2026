use std::collections::HashSet;

use common::{DefaultArgs, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<String>,
}

#[derive(Debug)]
struct Day;

#[instrument]
fn mul(btn: &str) -> Box<dyn Fn(i64) -> i64> {
    let btn = btn.to_string();
    return Box::new(move |num| num * btn.get(2..(btn.len() - 1)).unwrap().parse::<i64>().unwrap());
}

#[instrument]
fn div(btn: &str) -> Box<dyn Fn(i64) -> i64> {
    let btn = btn.to_string();
    return Box::new(move |num| num / btn.get(2..(btn.len() - 1)).unwrap().parse::<i64>().unwrap());
}

#[instrument]
fn replace(btn: &str) -> Box<dyn Fn(i64) -> i64> {
    let btn = btn.to_string();
    return Box::new(move |num| {
        let binding = btn.replace("[", "").replace("]", "");
        let (before, after) = binding.split_once("->").unwrap();
        num.to_string()
            .replace(before, after)
            .parse::<i64>()
            .unwrap()
    });
}

fn append(btn: &str) -> Box<dyn Fn(i64) -> i64> {
    let btn = btn.to_string();
    return Box::new(move |num| {
        num * 10 + btn.get(1..(btn.len() - 1)).unwrap().parse::<i64>().unwrap()
    });
}

fn backspace() -> Box<dyn Fn(i64) -> i64> {
    return Box::new(|num| num / 10);
}

fn octal() -> Box<dyn Fn(i64) -> i64> {
    return Box::new(|num| format!("{:o}", num).parse::<i64>().unwrap());
}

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
                .next()
                .unwrap()
                .split_ascii_whitespace()
                .map(|s| s.to_owned())
                .collect_vec(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        // Make lambdas for each button
        let funcs: Vec<Box<dyn Fn(i64) -> i64>> = input
            .values
            .iter()
            .map(|btn| {
                if btn.contains("*") {
                    mul(btn)
                } else if btn.contains("/") {
                    div(btn)
                } else if btn.contains("->") {
                    replace(btn)
                } else if btn.contains("bksp") {
                    backspace()
                } else if btn.contains("oct") {
                    octal()
                } else {
                    append(btn)
                }
            })
            .collect_vec();

        // Now we do a small search for all numbers we can create with three presses. We queue the states and remember the already seen states
        let mut queue = Vec::new();
        // State is (number, button pushes)
        queue.push((0, 0));
        let mut seen_states: HashSet<(i64, i64)> = HashSet::new();
        let mut final_values: HashSet<i64> = HashSet::new();
        while let Some(state) = queue.pop() {
            if seen_states.contains(&state) {
                continue;
            }

            seen_states.insert(state);

            if state.1 == 3 {
                final_values.insert(state.0);
                continue;
            }

            for func in funcs.iter() {
                queue.push((func(state.0), state.1 + 1));
            }
        }

        final_values.into_iter().sum::<i64>()
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part2(&self, input: &Input) -> i64 {
        // Make lambdas for each button
        let funcs: Vec<Box<dyn Fn(i64) -> i64>> = input
            .values
            .iter()
            .map(|btn| {
                if btn.contains("*") {
                    mul(btn)
                } else if btn.contains("/") {
                    div(btn)
                } else if btn.contains("->") {
                    replace(btn)
                } else if btn.contains("bksp") {
                    backspace()
                } else if btn.contains("oct") {
                    octal()
                } else {
                    append(btn)
                }
            })
            .collect_vec();

        // We only need to store the number and not the number of button presses now
        let mut queue = Vec::new();
        // State is (number, button pushes)
        queue.push(0);
        let mut seen_states: HashSet<i64> = HashSet::new();
        while let Some(state) = queue.pop() {
            if seen_states.contains(&state) {
                continue;
            }

            seen_states.insert(state);

            for func in funcs.iter() {
                let result = func(state);
                if result > 9999 {
                    continue;
                }
                queue.push(result);
            }
        }

        seen_states.into_iter().sum::<i64>()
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
