//! Command line interface.

pub(crate) use clap::{Parser, ValueEnum};

/// CLI parsing.
#[derive(Parser, Debug)]
#[command(version, about, long_about = "Advent-of-code CLI.")]
pub(crate) struct Cli {
    /// Solution year.
    pub(crate) year: u16,
    /// Solution day.
    pub(crate) day: u8,
    /// The run mode (run, test).
    #[arg(value_enum)]
    pub(crate) mode: Mode,
    /// Which part to run.
    #[arg(short, long, default_value = "1")]
    pub(crate) part: u8,
    /// Verbose flag.
    #[arg(short, long)]
    pub(crate) verbose: bool,
}

/// Run mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub(crate) enum Mode {
    /// The run main solution.
    Run,
    /// Run the test solution.
    Test,
}
