use common::{DefaultArgs, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<Vec<i64>>,
}

struct Day;

impl Solution for Day {
    type Args = DefaultArgs;
    type Input = Input;
    type Part1 = i64;
    type Part2 = i64;

    fn new(_args: Self::Args) -> Self {
        Self
    }

    #[instrument(ret, level = Level::DEBUG)]
    fn parse(&self, input: &str) -> Input {
        Input {
            values: input
                .lines()
                .filter(|line| !line.is_empty())
                .map(|line| {
                    line.split_ascii_whitespace()
                        .map(|v| v.parse::<i64>().unwrap())
                        .collect()
                })
                .collect_vec(),
        }
    }

    #[instrument(ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        debug!("Solving part 1");
        0
    }

    #[instrument(ret, level = Level::DEBUG)]
    fn part2(&self, input: &Input) -> i64 {
        debug!("Solving part 2");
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
