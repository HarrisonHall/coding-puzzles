//! Framework.

use std::collections::HashMap;

use clap::{Parser, ValueEnum};

/// Framework for advent-of-code.
pub struct Framework {
    solutions: HashMap<(u16, u8), Box<dyn Solution>>,
    inputs: HashMap<(u16, u8), String>,
    test_inputs: HashMap<(u16, u8), String>,
}

impl Framework {
    /// Create a new framework.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a solution.
    pub fn register_solution(&mut self, year: u16, day: u8, solution: impl Solution + 'static) {
        self.solutions.insert((year, day), Box::new(solution));
    }

    /// Register input.
    pub fn register_input(&mut self, year: u16, day: u8, input: impl Into<String>, is_test: bool) {
        if !is_test {
            self.inputs.insert((year, day), input.into());
        } else {
            self.test_inputs.insert((year, day), input.into());
        }
    }

    /// Register input.
    pub fn register_embedded_inputs<Inputs>(&mut self, inputs: &Inputs)
    where
        Inputs: rust_embed::Embed,
    {
        for filename in Inputs::iter() {
            let input: String = match Inputs::get(&filename) {
                Some(data) => match str::from_utf8(&data.data) {
                    Ok(s) => String::from(s),
                    Err(_) => {
                        log::warn!("Data in {filename} is not utf-8.");
                        continue;
                    }
                },
                None => {
                    log::warn!("Filename has no data: {filename}.");
                    continue;
                }
            };
            let mut parts = filename.split("/");
            let year: u16 = match parts.next().unwrap_or("").parse() {
                Ok(y) => y,
                Err(e) => {
                    log::warn!("File does not have year: {filename} ({e})");
                    continue;
                }
            };
            let day: u8 = match parts.next().unwrap_or("")[3..].parse() {
                Ok(d) => d,
                Err(e) => {
                    log::warn!("File does not have day: {filename} ({e})");
                    continue;
                }
            };

            if filename.ends_with("input") {
                self.register_input(year, day, input, false);
            } else if filename.ends_with("test") {
                self.register_input(year, day, input, true);
            } else {
                log::warn!("Filename is not input or test: {filename}");
            }
        }
    }

    /// Run the cli.
    pub fn cli(&self) -> anyhow::Result<()> {
        let cli = Cli::parse();

        // TODO - logging.

        let inputs = self.get_input(cli.year, cli.day, cli.mode)?;
        let sol = self.get_solution(cli.year, cli.day)?;

        match cli.part {
            1 => sol.solution_part1(&inputs)?,
            2 => sol.solution_part2(&inputs)?,
            _ => anyhow::bail!("Invalid solution part: {}", cli.part),
        }

        Ok(())
    }

    fn get_input(&self, year: u16, day: u8, mode: Mode) -> anyhow::Result<&str> {
        match mode {
            Mode::Run => {
                if let Some(input) = self.inputs.get(&(year, day)) {
                    return Ok(input.as_str());
                }
                anyhow::bail!("No input for year {year} day {day}.");
            }
            Mode::Test => {
                if let Some(input) = self.test_inputs.get(&(year, day)) {
                    return Ok(input.as_str());
                }
                anyhow::bail!("No test for year {year} day {day}.");
            }
        }
    }

    fn get_solution(&self, year: u16, day: u8) -> anyhow::Result<&Box<dyn Solution>> {
        if let Some(sol) = self.solutions.get(&(year, day)) {
            return Ok(sol);
        }
        anyhow::bail!("No solution for year {year} day {day}.");
    }
}

impl Default for Framework {
    fn default() -> Self {
        Self {
            solutions: HashMap::new(),
            inputs: HashMap::new(),
            test_inputs: HashMap::new(),
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = "Advent-of-code CLI.")]
struct Cli {
    /// Solution year.
    year: u16,
    /// Solution day.
    day: u8,
    /// The run mode (run, test).
    #[arg(value_enum)]
    mode: Mode,
    /// Which part to run.
    #[arg(short, long, default_value = "1")]
    part: u8,
    /// Verbose flag.
    #[arg(short, long)]
    verbose: bool,
}

/// Run mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Mode {
    /// The run main solution.
    Run,
    /// Run the test solution.
    Test,
}

/// A day challenge solution.
pub trait Solution {
    /// The part 1 solution.
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        anyhow::bail!("Unimplemented.");
    }

    /// The part 2 solution.
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        anyhow::bail!("Unimplemented.");
    }
}
