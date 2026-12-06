use std::{
    cell,
    collections::{HashMap, HashSet},
};

use common::{DefaultArgs, Grid, Pos, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<(i64, Vec<i64>)>,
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
                    let (start, rest) = line.split_once("-").unwrap();
                    (
                        start.parse::<i64>().unwrap(),
                        rest.split(",")
                            .map(|v| v.parse::<i64>().unwrap())
                            .collect_vec(),
                    )
                })
                .collect_vec(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        // I think since we don't know the orientation of the links, we need to find a way to incrementally build a grid until a conflict exists
        // So if we place a light and then try to make connections until we find a contradiction we can then exclude that solution
        // We might be able to start by finding the 4 corners and all of the edges since they will only have 2 (corners) or 3 (edges) connections

        // First, make a map for all connections
        let mut connections: HashMap<i64, Vec<i64>> = HashMap::new();
        for spec in input.values.iter() {
            if !connections.contains_key(&spec.0) {
                connections.insert(spec.0, Vec::new());
            }
            let existing_connections = connections.get_mut(&spec.0).unwrap();
            for conn in spec.1.iter() {
                if !existing_connections.contains(conn) {
                    existing_connections.push(*conn);
                }
            }

            for conn in spec.1.iter() {
                if !connections.contains_key(conn) {
                    connections.insert(*conn, vec![spec.0]);
                } else {
                    connections.get_mut(conn).unwrap().push(spec.0);
                }
            }
        }

        // OK, so the algorithm is going to be to find all of the outside edges, eliminate them all and then keep going until we only have one left
        // No need to actually place them

        while connections.len() > 1 {
            let cells_to_remove = connections
                .iter()
                .filter(|(_, v)| v.len() <= 3)
                .map(|(k, _)| *k)
                .collect_vec();

            connections = connections
                .into_iter()
                .filter(|(k, _)| !cells_to_remove.contains(k))
                .map(|(k, v)| {
                    (
                        k,
                        v.into_iter()
                            .filter(|c| !cells_to_remove.contains(c))
                            .collect_vec(),
                    )
                })
                .collect();
        }

        *connections.iter().next().unwrap().0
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
