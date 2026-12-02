use crate::logging::init_logging;
use clap::{Args, Parser};
use std::fmt::Display;
use std::fs;
use std::time::Instant;
use tracing::info;

/// Common CLI flags shared by every day's binary.
///
/// To add day-specific flags, embed this in a custom `Parser` struct with
/// `#[command(flatten)]` and implement [`HasBaseArgs`]:
///
/// ```ignore
/// #[derive(clap::Parser, Debug)]
/// struct MyArgs {
///     #[command(flatten)]
///     base: common::BaseArgs,
///     #[arg(long, default_value_t = 100)]
///     steps: usize,
/// }
///
/// impl common::HasBaseArgs for MyArgs {
///     fn base(&self) -> &common::BaseArgs {
///         &self.base
///     }
/// }
/// ```
#[derive(Args, Debug, Clone)]
pub struct BaseArgs {
    /// Path to the puzzle input file (defaults to <crate>/src/data.txt)
    #[arg(long)]
    pub data_file: Option<String>,

    /// Enable debug logging
    #[arg(short, long)]
    pub debug: bool,

    /// Run only part 1 or part 2 (runs both if omitted)
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
    pub part: Option<u8>,
}

/// Default CLI arguments when a day does not need extra flags.
#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct DefaultArgs {
    #[command(flatten)]
    pub base: BaseArgs,
}

/// Trait implemented by any CLI argument struct that embeds [`BaseArgs`].
pub trait HasBaseArgs: Parser {
    fn base(&self) -> &BaseArgs;
}

impl HasBaseArgs for DefaultArgs {
    fn base(&self) -> &BaseArgs {
        &self.base
    }
}

/// Interface implemented by each day's puzzle solution.
pub trait Solution: Sized {
    type Args: HasBaseArgs;
    type Input;
    type Part1: Display;
    type Part2: Display;

    fn new(args: Self::Args) -> Self;
    fn parse(&self, input: &str) -> Self::Input;
    fn part1(&self, input: &Self::Input) -> Self::Part1;
    fn part2(&self, input: &Self::Input) -> Self::Part2;
}

/// Parse CLI args, initialize logging, load the input file, and execute `S`.
pub fn run<S: Solution>(manifest_dir: &str) {
    let args = S::Args::parse();
    let base = args.base().clone();
    init_logging(base.debug);

    let data_file = base
        .data_file
        .unwrap_or_else(|| format!("{manifest_dir}/src/data.txt"));
    let raw = fs::read_to_string(&data_file)
        .unwrap_or_else(|e| panic!("Failed to read '{data_file}': {e}"));

    let solution = S::new(args);

    let t0 = Instant::now();
    let input = solution.parse(&raw);
    info!("Parsed in {:?}", t0.elapsed());

    if base.part.is_none() || base.part == Some(1) {
        let t1 = Instant::now();
        let result1 = solution.part1(&input);
        println!("Part 1: {result1} ({:?})", t1.elapsed());
    }

    if base.part.is_none() || base.part == Some(2) {
        let t2 = Instant::now();
        let result2 = solution.part2(&input);
        println!("Part 2: {result2} ({:?})", t2.elapsed());
    }
}
