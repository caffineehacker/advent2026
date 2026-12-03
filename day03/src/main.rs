use clap::Parser;
use common::{Grid, Pos};
use itertools::Itertools;
use std::fs;
use std::time::Instant;
use tracing::{debug, info};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long)]
    data_file: Option<String>,
    #[arg(short, long)]
    debug: bool,
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,
}

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Grid<char>,
}

fn main() {
    let args = Args::parse();
    common::init_logging(args.debug);

    let data_file = args
        .data_file
        .unwrap_or_else(|| format!("{}/src/data.txt", env!("CARGO_MANIFEST_DIR")));
    let raw = fs::read_to_string(&data_file)
        .unwrap_or_else(|e| panic!("Failed to read '{data_file}': {e}"));

    let t0 = Instant::now();
    let input = parse(&raw);
    info!("Parsed in {:?}", t0.elapsed());

    if args.part.is_none() || args.part == Some(1) {
        let t1 = Instant::now();
        let result1 = part1(&input);
        println!("Part 1: {result1} ({:?})", t1.elapsed());
    }

    if args.part.is_none() || args.part == Some(2) {
        let t2 = Instant::now();
        let result2 = part2(&input);
        println!("Part 2: {result2} ({:?})", t2.elapsed());
    }
}

fn part1(input: &Input) -> i64 {
    debug!(rows = input.values.height, "Solving part 1");
    // The process is to find each # and then find each other # in the same row after it followed by scaning rows below
    let mut count = 0;
    for (pos, c) in input.values.iter_positions() {
        if *c != '#' {
            continue;
        }
        let mut upper_right = pos.step(common::Direction::Right);
        while input.values.in_bounds(upper_right) {
            if *input.values.get(upper_right).unwrap() == '#' {
                let x_gap = upper_right.x - pos.x;
                let bottom_left = Pos::new(pos.x, pos.y + x_gap);
                let bottom_right = Pos::new(upper_right.x, upper_right.y + x_gap);

                if input.values.get(bottom_left).cloned() == Some('#')
                    && input.values.get(bottom_right).cloned() == Some('#')
                {
                    count += 1;
                }
            }

            upper_right = upper_right.step(common::Direction::Right);
        }
    }
    count
}

fn part2(input: &Input) -> i64 {
    debug!(rows = input.values.height, "Solving part 2");
    // Same as part 1, but more places we need to check
    // To avoid duplicate counting, we must go to the right at least one square from our starting point to find the second point and then we must go down at least one square from there
    let mut count = 0;
    for x in 0..input.values.width {
        for y in 0..input.values.height {
            let upper_left = Pos::new(x, y);
            if *input.values.get(upper_left).unwrap() == '#' {
                // Now look for a potential match. We will not accept straight down since that will duplicate it
                for ur_x in (upper_left.x + 1)..input.values.width {
                    for ur_y in upper_left.y..input.values.height {
                        let upper_right = Pos::new(ur_x, ur_y);
                        if *input.values.get(upper_right).unwrap() == '#' {
                            // now find the mirrors to see if they are # too
                            let bottom_right = Pos::new(ur_x - (ur_y - y), ur_y + ur_x - x);
                            let bottom_left = Pos::new(x - (ur_y - y), y + ur_x - x);
                            if input.values.get(bottom_left).cloned() == Some('#')
                                && input.values.get(bottom_right).cloned() == Some('#')
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    count
}

fn parse(input: &str) -> Input {
    Input {
        values: Grid::from_char_str(input),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests.txt");

    #[test]
    fn test_part1() {
        common::init_test_logging();
        common::run_part1_cases(TEST_FILE, parse, part1);
    }

    #[test]
    fn test_part2() {
        common::init_test_logging();
        common::run_part2_cases(TEST_FILE, parse, part2);
    }
}
