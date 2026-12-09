use common::{DefaultArgs, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

#[derive(Debug)]
struct Day;

impl Solution for Day {
    type Args = DefaultArgs;
    type Input = Input;
    type Part1 = String;
    type Part2 = i64;

    fn new(_args: Self::Args) -> Self {
        Self
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn parse(&self, input: &str) -> Input {
        Input {
            seed: input
                .lines()
                .filter(|line| line.starts_with("Seed:"))
                .next()
                .unwrap()
                .replace("Seed: ", ""),
            start: input
                .lines()
                .filter(|line| line.starts_with("Password start: "))
                .next()
                .unwrap()
                .replace("Password start: ", "")
                .parse::<usize>()
                .unwrap(),
            length: input
                .lines()
                .filter(|line| line.starts_with("Password length: "))
                .next()
                .unwrap()
                .replace("Password length: ", "")
                .parse::<usize>()
                .unwrap(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> String {
        /*
        On each step N (starting with N=1), find the N letters that start from the Nth letter in the string,
        and copy those letters in the reverse order to the end of the string. So, step 1 would use just the
        first letter of the string, step 2 would use the 2 letters starting with the 2nd letter in the string,
        step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.
         */

        let minimum_size_needed = input.start + input.length;
        let mut current = input.seed.clone();
        let mut n = 1;
        while current.len() < minimum_size_needed {
            debug!(n, current);
            let substring: String = current[(n - 1)..(n + n - 1)].chars().rev().collect();
            current = current + &substring;
            n += 1;
        }
        current[(input.start - 1)..(input.start + input.length - 1)].to_owned()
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
