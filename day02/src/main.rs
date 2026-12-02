use clap::Parser;
use itertools::Itertools;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long, default_value = "")]
    data_file: String,
    #[arg(long)]
    debug: bool,
}

// #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
// struct Position {
//     x: i64,
//     y: i64,
// }

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<char>,
}

fn main() {
    let args = Args::parse();
    let data_file = if args.data_file.is_empty() {
        format!("{}/src/data.txt", env!("CARGO_MANIFEST_DIR"))
    } else {
        args.data_file
    };

    let input = parse(&data_file);

    let result1 = part1(&input);
    println!("Part1: {}", result1);

    println!("Part 2: {}", part2(&input))
}

fn part1(input: &Input) -> i64 {
    let path = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    // take the input and map it to the index of the char, then reduce adding the diff or a full loop if negative
    input
        .values
        .iter()
        .map(|c| path.iter().find_position(|ch| *c == **ch).unwrap().0)
        .fold((0, None), |acc, e| {
            return if acc.1.is_none() {
                (if e == 0 { path.len() } else { e }, Some(e))
            } else {
                let prev = acc.1.unwrap();
                let addition = if prev >= e {
                    (path.len() - prev) + e
                } else {
                    e - prev
                };
                (acc.0 + addition, Some(e))
            };
        })
        .0 as i64
}

fn part2(input: &Input) -> i64 {
    let path = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut remaining_options: HashMap<usize, usize> = input
        .values
        .iter()
        .sorted()
        .chunk_by(|c| **c)
        .into_iter()
        .map(|(k, v)| {
            (
                path.iter().find_position(|c| **c == k).unwrap().0,
                v.count(),
            )
        })
        .collect();

    let mut current_dist = 0;
    let mut current_index = 0;

    while !remaining_options.is_empty() {
        if remaining_options.get(&current_index).is_some() {
            let count_remaining = remaining_options.get_mut(&current_index).unwrap();
            *count_remaining -= 1;
            if *count_remaining == 0 {
                remaining_options.remove(&current_index);
            }

            current_dist += path.len();
        } else {
            let mut target = if current_index == 0 {
                path.len() - 1
            } else {
                current_index - 1
            };
            while !remaining_options.contains_key(&target) {
                target = if target == 0 {
                    path.len() - 1
                } else {
                    target - 1
                }
            }
            let count_remaining = remaining_options.get_mut(&target).unwrap();
            *count_remaining -= 1;
            if *count_remaining == 0 {
                remaining_options.remove(&target);
            }

            current_dist += if target <= current_index {
                (path.len() - current_index) + target
            } else {
                target - current_index
            };

            current_index = target
        }
    }

    current_dist as i64
}

fn parse(file: &str) -> Input {
    let file = File::open(file).expect("Failed to open file");
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader
        .lines()
        .map(|line| line.expect("Failed to read line"))
        .collect();

    Input {
        values: lines.get(0).unwrap().chars().collect_vec(),
    }

    /*
     * Alternative implementations:
     */

    // Two sections separated by a newline
    // Input {
    //     first: lines
    //         .iter()
    //         .take_while(|line| !line.is_empty())
    //         .map(|line| line.split_once('|').unwrap())
    //         .map(|(a, b)| (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap()))
    //         .collect_vec(),
    //     second: lines
    //         .iter()
    //         .skip_while(|line| !line.is_empty())
    //         .filter(|line| !line.is_empty())
    //         .map(|line| {
    //             line.split(',')
    //                 .map(|page| page.parse::<i64>().unwrap())
    //                 .collect_vec()
    //         })
    //         .collect_vec(),
    // }

    // Creates a HashMap<char, Vec<Position>>
    // let map_limits = Position {
    //     x: lines[0].len() as i64,
    //     y: lines.len() as i64,
    // };

    // Input {
    //     antennas: lines
    //         .into_iter()
    //         .enumerate()
    //         .flat_map(|(y, line)| {
    //             line.chars()
    //                 .enumerate()
    //                 .filter(|(_, c)| *c != '.')
    //                 .map(|(x, c)| {
    //                     (
    //                         c,
    //                         Position {
    //                             x: x as i64,
    //                             y: y as i64,
    //                         },
    //                     )
    //                 })
    //                 .collect_vec()
    //         })
    //         .sorted_by(|(a, _), (b, _)| Ord::cmp(a, b))
    //         .chunk_by(|(c, _)| *c)
    //         .into_iter()
    //         .map(|(c, positions)| (c, positions.map(|(_, p)| p).collect_vec()))
    //         .collect(),
    //     map_limits,
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = parse(&(env!("CARGO_MANIFEST_DIR").to_owned() + "/src/test1.txt"));
        let result1 = part1(&input);

        assert_eq!(result1, 16);
    }

    #[test]
    fn test_part2() {
        let input = parse(&(env!("CARGO_MANIFEST_DIR").to_owned() + "/src/test2.txt"));
        let result2 = part2(&input);

        assert_eq!(result2, 32);
    }
}
