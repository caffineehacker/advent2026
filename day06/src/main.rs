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
    fn part2(&self, input: &Input) -> i64 {
        // Initial logic is the same as part 1, but we need to actually make the grid this time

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

        let grid_size = connections.len().isqrt() as i64;
        let mut grid = Grid::with_initial_value(grid_size, grid_size, 0);
        let mut placed_numbers = HashSet::new();

        // Once we place the first edge, everything should just fall into place easily...
        let corners = connections
            .iter()
            .filter(|(_, v)| v.iter().filter(|c| !placed_numbers.contains(*c)).count() == 2)
            .collect_vec();
        let edges = connections
            .iter()
            .filter(|(_, v)| v.iter().filter(|c| !placed_numbers.contains(*c)).count() == 3)
            .collect_vec();

        let first_corner = *corners.get(0).unwrap().0;
        *grid.get_mut(Pos::new(0, 0)).unwrap() = first_corner;
        placed_numbers.insert(first_corner);

        // Do the top edge
        for i in 1..grid_size {
            let left_cell = grid.get(Pos::new(i - 1, 0)).unwrap();
            let cell = edges
                .iter()
                .filter(|(num, conns)| !placed_numbers.contains(*num) && conns.contains(left_cell))
                .next()
                .or(corners
                    .iter()
                    .filter(|(num, conns)| {
                        !placed_numbers.contains(*num) && conns.contains(left_cell)
                    })
                    .next())
                .unwrap();
            placed_numbers.insert(*cell.0);
            *grid.get_mut(Pos::new(i, 0)).unwrap() = *cell.0;
        }

        for y in 1..grid_size {
            for x in 0..grid_size {
                // We need to find the value that has a neighbor of th value above and has not been placed yet. Should only be one
                let above_value = grid.get(Pos::new(x, y - 1)).unwrap();
                debug!(above_value = above_value, x = x, y = y);
                let cell_value = connections
                    .get(above_value)
                    .unwrap()
                    .iter()
                    .filter(|c| !placed_numbers.contains(*c))
                    .next()
                    .unwrap();
                *grid.get_mut(Pos::new(x, y)).unwrap() = *cell_value;
                placed_numbers.insert(*cell_value);
            }
        }

        // Now we have the full grid with numbers
        debug!(grid = ?grid);

        // Let's find the reference values and their coordinates
        // The light with ID 1 goes at coordinates 47,30.
        // The light with ID 2 goes at coordinates 29,59.
        // The light with ID 3 goes at coordinates 56,35

        let light_1 = grid.find(|c| *c == 1).unwrap();
        let light_2 = grid.find(|c| *c == 2).unwrap();
        let light_3 = grid.find(|c| *c == 3).unwrap();

        debug!(?light_1, ?light_2, ?light_3);

        let light_2026 = grid.find(|c| *c == 2026).unwrap();

        // We have scaling + a constant factor
        // The diff gives us a scale, but what is the constant
        // Actually, the diff tells us the scale is 1:1 when we get lucky and the rotation is correct so all we need was the location of 2026 and the offset is obvious

        println!("{},{}", light_2026.x, light_2026.y);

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
