use common::{DefaultArgs, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<Vec<char>>,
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
                .map(|line| line.chars().collect_vec())
                .collect_vec(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        // For each entry, create sequences starting with 1 character and keep expanding until we find one that works. Keep question marks and replace them when a match is seend.
        let mut count = 0;
        for barcode in input.values.iter() {
            for i in 1..=barcode.len() {
                // i is the length of the run to check
                let mut run = barcode[0..i].to_vec();
                let mut start_index = i;
                let mut valid = true;
                while start_index < barcode.len() && valid {
                    for z in start_index..barcode.len().min(start_index + run.len()) {
                        let run_index = z - start_index;
                        if run[run_index] == '?' {
                            run[run_index] = barcode[z];
                        }

                        if barcode[z] != run[run_index] && barcode[z] != '?' {
                            valid = false;
                        }
                    }

                    start_index += run.len();
                }

                if valid {
                    count += run.len();
                    break;
                }
            }
        }

        count as i64
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part2(&self, input: &Input) -> i64 {
        self.part1(&Input {
            values: vec![input.values.concat()],
        })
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
