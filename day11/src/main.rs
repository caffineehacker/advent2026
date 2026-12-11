use std::{
    collections::{HashSet, VecDeque},
    os::linux::raw::stat,
};

use common::{DefaultArgs, Solution};
use itertools::Itertools;
use rayon::iter::IntoParallelRefIterator;
use rayon::prelude::*;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
enum InstructionType {
    Add(i64),
    SubAccFrom(i64),
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Conditional {
    None,
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug, Clone, Hash)]
struct Instruction {
    instruction_type: InstructionType,
    conditional: Conditional,
}

#[derive(Debug, Clone, Hash)]
struct Input {
    values: Vec<Instruction>,
}

fn calculate(mut acc: i64, instructions: &Vec<Instruction>) -> i64 {
    for instr in instructions.iter() {
        if !match instr.conditional {
            Conditional::GreaterThan(val) => acc > val,
            Conditional::LessThan(val) => acc < val,
            Conditional::None => true,
        } {
            continue;
        }
        match instr.instruction_type {
            InstructionType::Add(val) => {
                acc += val;
            }
            InstructionType::SubAccFrom(val) => {
                acc = val - acc;
            }
        }
    }

    acc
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
                    let parts = line.split_ascii_whitespace().collect_vec();
                    Instruction {
                        instruction_type: if parts[2] == "acc" {
                            InstructionType::Add(parts[4].parse::<i64>().unwrap())
                        } else {
                            InstructionType::SubAccFrom(parts[2].parse::<i64>().unwrap())
                        },
                        conditional: if parts.len() > 4 && parts[parts.len() - 4] == "if" {
                            if parts[parts.len() - 2] == ">" {
                                Conditional::GreaterThan(
                                    parts[parts.len() - 1].parse::<i64>().unwrap(),
                                )
                            } else {
                                Conditional::LessThan(
                                    parts[parts.len() - 1].parse::<i64>().unwrap(),
                                )
                            }
                        } else {
                            Conditional::None
                        },
                    }
                })
                .collect_vec(),
        }
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part1(&self, input: &Input) -> i64 {
        calculate(2026, &input.values)
    }

    #[instrument(skip_all, ret, level = Level::DEBUG)]
    fn part2(&self, input: &Input) -> i64 {
        // If we sorta run things in reverse and track the possible values and dedupe at each step we can do this
        let instructions = input.values.iter().cloned().rev().collect_vec();
        let instructions_count = instructions.len();
        debug!(instructions_count);

        // A state is the range of values low to high inclusive
        let mut states = vec![(2026, 2026)];
        let mut loop_count = 0;
        let mut instruction_index = 0;
        while instruction_index != instructions_count {
            loop_count += 1;
            debug!(loop_count, state_size = states.len());
            states = states
                .par_iter()
                .cloned()
                .map(|(old_value_low, old_value_high)| {
                    let instruction = &instructions[instruction_index];

                    // Note! New low and high may actually be reversed at this point
                    let temp_new_value_low = match instruction.instruction_type {
                        // acc + val = next -> acc = next - val
                        InstructionType::Add(val) => old_value_low - val,
                        // This ends up going from val - acc = next to acc = val - next
                        InstructionType::SubAccFrom(val) => val - old_value_low,
                    };
                    let temp_new_value_high = match instruction.instruction_type {
                        // acc + val = next -> acc = next - val
                        InstructionType::Add(val) => old_value_high - val,
                        // This ends up going from val - acc = next to acc = val - next
                        InstructionType::SubAccFrom(val) => val - old_value_high,
                    };
                    let new_value_low = temp_new_value_high.min(temp_new_value_low);
                    let new_value_high = temp_new_value_high.max(temp_new_value_low);

                    let mut states = vec![];
                    // So now we might have a split, if the current value fails or passes the conditional
                    // We can keep any original values which would have failed the conditional and any newly mapped values that would pass the conditional
                    match instruction.conditional {
                        Conditional::GreaterThan(gt_val) => {
                            if old_value_low <= gt_val {
                                states.push((old_value_low, old_value_high.min(gt_val)));
                            }

                            if new_value_high > gt_val {
                                states.push((new_value_low.max(gt_val + 1), new_value_high));
                            }
                        }
                        Conditional::LessThan(lt_val) => {
                            if old_value_high >= lt_val {
                                states.push((old_value_low.max(lt_val), old_value_high));
                            }

                            if new_value_low < lt_val {
                                states.push((new_value_low, new_value_high.min(lt_val - 1)));
                            }
                        }
                        Conditional::None => {
                            states.push((new_value_low, new_value_high));
                        }
                    }

                    states
                })
                .flatten()
                .collect();
            states.sort_unstable();

            // Now to merge ranges
            let mut merged: Vec<(i64, i64)> = Vec::with_capacity(states.len());
            for (lo, hi) in states {
                if let Some(last) = merged.last_mut()
                    && last.1 + 1 >= lo
                {
                    last.1 = last.1.max(hi);
                } else {
                    merged.push((lo, hi));
                }
            }
            states = merged;

            instruction_index += 1;
        }

        states.iter().map(|(start, end)| (end - start) + 1).sum()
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
