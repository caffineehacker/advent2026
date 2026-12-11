use common::{DefaultArgs, Solution};
use itertools::Itertools;
use tracing::{Level, debug, instrument};

#[derive(Debug, Clone, Hash)]
enum InstructionType {
    Add(i64),
    SubAccFrom(i64),
}

#[derive(Debug, Clone, Hash)]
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
        let mut acc = 2026;
        for instr in input.values.iter() {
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
