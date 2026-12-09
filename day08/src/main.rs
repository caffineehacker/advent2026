use common::{DefaultArgs, Solution};
use indicatif::ProgressStyle;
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
    type Part2 = String;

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
    fn part2(&self, input: &Input) -> String {
        // We know we can throw away old prefix data, but we also probably know we can skip some data we will never hit far out by calculating
        // the max the N can be
        // The length added each day is N, so that's 1+2+3+4+5+6
        // The total length of the string is seed_length + (1+N)*(N/2) for even numbers of N
        // So since we'll need a length of new_start + length we can figure out what number N we'll need
        // That is, seed_length + N/2 + N^2/2 = ?
        // I guess I can figure this out with math, but I'll brute force it
        let new_start = input.start + 100000000000000;
        let minimum_size_needed = new_start + input.length;

        let mut max_n = 100;
        while input.seed.len() + (1 + max_n) * (max_n / 2) < minimum_size_needed {
            max_n += 2;
        }
        debug!(max_n);

        // Ok, the next thing is that we could work backwards and not actually do every N, but I think we will still need a lot
        // For example, when N=100 we'll need 100 chars starting at the 100th char so we'll need to process the N nmbers
        // that populate those characters which might be much less than 100 and allow us to skip a lot of N values,
        // What does it take to trace a single character back to the start?

        let mut solution = "".to_owned();
        for i in 0..input.length {
            debug!(i);
            // What N value is needed to get this value and then how far into that N is it?
            let mut current_char_position = new_start + i;

            while current_char_position > input.seed.len() {
                debug!(current_char_position);
                let mut n_required = 0;
                // For odd, that would be 1+2+3+4+5 you need (1+5)*(5/2) + (5/2 + 1) == (6)(2) + (2 + 1)
                while input.seed.len()
                    + (1 + n_required) * (n_required / 2)
                    + ((n_required % 2) * ((n_required / 2) + 1))
                    < current_char_position
                {
                    n_required += 1;
                }
                debug!(n_required);

                let n_end_index = input.seed.len()
                    + (1 + n_required) * (n_required / 2)
                    + ((n_required % 2) * ((n_required / 2) + 1));
                debug!(n_end_index);
                let distance_from_end = n_end_index - (current_char_position - 1);
                debug!(distance_from_end);
                current_char_position = (n_required - 1) + distance_from_end;
            }
            debug!(current_char_position);

            solution = solution + &input.seed[(current_char_position - 1)..(current_char_position)];
        }

        return solution;

        // let mut trimmed_start = 0;
        // let mut current = input.seed.clone();
        // let mut n = 1;
        // let progress = indicatif::ProgressBar::new(max_n as u64)
        //     .with_style(ProgressStyle::with_template("{msg}\n{wide_bar} {pos}/{len}").unwrap());
        // while current.len() + trimmed_start < minimum_size_needed {
        //     progress.inc(1);
        //     progress.set_position(n as u64);
        //     progress.set_message(format!(
        //         "{} of {}, current.len() == {}",
        //         n,
        //         max_n,
        //         current.len()
        //     ));
        //     debug!(n, current);
        //     let n_start = n - 1 - trimmed_start;
        //     let n_end = n_start + n;
        //     let substring: String = current[n_start..n_end].chars().rev().collect();
        //     // We can remove everything up to and including n_start since we won't need to use it again (assuming also that password start is after it).
        //     let to_trim = if n < input.start { n_start + 1 } else { 0 };

        //     current = current[to_trim..].to_string() + &substring;
        //     trimmed_start += to_trim;
        //     n += 1;
        // }
        // current[(new_start - 1 - trimmed_start)..(new_start - trimmed_start + input.length - 1)]
        //     .to_owned()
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
