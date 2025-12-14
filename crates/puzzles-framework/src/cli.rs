//! Command line interface.

pub(crate) use clap::{Parser, ValueEnum};

/// CLI parsing.
#[derive(Parser, Debug)]
#[command(version, about, long_about = "Advent-of-code CLI.")]
pub(crate) struct Cli {
    /// Puzzle type, e.g. aoc, leetcode.
    pub(crate) puzzle_set: PuzzleSet,
    /// Solution name, e.g. 2025-1, 1.
    pub(crate) solution: String,
    /// The run mode (run, test).
    #[arg(value_enum)]
    pub(crate) mode: Mode,
    /// Which part to run.
    #[arg(short, long, default_value = "1")]
    pub(crate) part: u8,
    /// Path to alternate input directory.
    #[arg(short, long)]
    pub(crate) inputs: Option<std::path::PathBuf>,
    /// Path to specific input file.
    #[arg(long)]
    pub(crate) file: Option<std::path::PathBuf>,
    /// Verbose flag.
    #[arg(short, long)]
    pub(crate) verbose: bool,
}

/// Solution set.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub(crate) enum PuzzleSet {
    /// Run leetcode solution.
    #[value(alias("lc"), hide = false)]
    Leetcode,
    /// Run advent-of-code solution.
    #[value(alias("aoc"), hide = false)]
    AdventOfCode,
}

impl AsRef<str> for PuzzleSet {
    fn as_ref(&self) -> &str {
        match *self {
            Self::Leetcode => "leetcode",
            Self::AdventOfCode => "advent-of-code",
        }
    }
}

impl std::fmt::Display for PuzzleSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_ref())
    }
}

/// Run mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub(crate) enum Mode {
    /// The run main solution.
    #[value(alias("r"), hide = false)]
    Run,
    /// Run the test solution.
    #[value(alias("t"), hide = false)]
    Test,
}
