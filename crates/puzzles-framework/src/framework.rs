//! Framework.

use std::collections::HashMap;

use crate::cli::{Cli, Mode, Parser, PuzzleSet};
use crate::solution::PuzzleSolution;

/// Framework for coding puzzles.
/// If using a path as input (regular or embedded), the layout should follow:
pub struct Framework {
    solutions: HashMap<String, Box<dyn PuzzleSolution>>,
    inputs: HashMap<String, String>,
    test_inputs: HashMap<String, String>,
}

impl Framework {
    /// Create a new framework.
    pub fn new() -> Self {
        crate::logging::init();
        Self::default()
    }

    /// Register a solution.
    pub fn register_solution(
        &mut self,
        name: impl Into<String>,
        solution: impl PuzzleSolution + 'static,
    ) {
        self.solutions.insert(name.into(), Box::new(solution));
    }

    /// Register an aoc solution.
    pub fn register_aoc_solution(&mut self, year: u16, day: u8, solution: impl PuzzleSolution + 'static) {
        let mode = PuzzleSet::AdventOfCode;
        self.register_solution(format!("{mode}/{year}/{day}"), solution);
    }

    /// Register a leetcode solution.
    pub fn register_leetcode_solution(
        &mut self,
        problem_num: u16,
        solution: impl PuzzleSolution + 'static,
    ) {
        let mode = PuzzleSet::Leetcode;
        self.register_solution(format!("{mode}/{problem_num}"), solution);
    }

    /// Register input.
    pub fn register_input(
        &mut self,
        name: impl Into<String>,
        input: impl Into<String>,
        is_test: bool,
    ) {
        let name = name.into();
        log::debug!("Registering solution name={name} test={is_test}.");
        if !is_test {
            self.inputs.insert(name, input.into());
        } else {
            self.test_inputs.insert(name, input.into());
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

            if filename.ends_with("input") {
                self.register_input(filename, input, false);
            } else if filename.ends_with("test") {
                self.register_input(filename, input, true);
            } else {
                log::warn!("Filename is not input or test: '{filename}'.");
            }
        }
    }

    /// Run the cli.
    pub fn cli(&self) -> anyhow::Result<()> {
        let cli = Cli::parse();

        if cli.verbose {
            log::set_max_level(log::LevelFilter::Debug);
        }

        log::info!("Puzzles: {} {}", cli.puzzle_set, cli.solution);

        let input_name = format!("{}/{}", cli.puzzle_set, cli.solution);

        let inputs = match (&cli.file, &cli.inputs) {
            (Some(file), None) => self.get_input_from_file(file)?,

            (None, Some(path)) => {
                todo!();
            }
            (Some(file), Some(path)) => {
                anyhow::bail!("Ambiguous input, both file and path specified.");
            }
            (None, None) => self.get_input_embedded(&input_name, cli.mode)?,
        };
        let sol = self.get_solution(&input_name)?;

        match cli.part {
            1 => sol.solution_part1(&inputs)?,
            2 => sol.solution_part2(&inputs)?,
            _ => anyhow::bail!("Invalid solution part: {}", cli.part),
        }

        Ok(())
    }

    fn get_input_from_path(&self, path: &std::path::PathBuf, mode: Mode) -> anyhow::Result<String> {
        todo!()
    }

    fn get_input_from_file(&self, file: &std::path::PathBuf) -> anyhow::Result<String> {
        if !file.exists() {
            anyhow::bail!("Input file does not exist: '{file:?}'.");
        }
        if !file.is_file() {
            anyhow::bail!("Input file is not a file: '{file:?}'.");
        }
        match std::fs::read_to_string(file) {
            Ok(s) => Ok(s),
            Err(e) => anyhow::bail!("Failed to read file: {e}"),
        }
    }

    fn get_input_embedded(&self, name: impl AsRef<str>, mode: Mode) -> anyhow::Result<String> {
        let name = name.as_ref();
        match mode {
            Mode::Run => {
                if let Some(input) = self.inputs.get(&format!("{name}/input")) {
                    return Ok(input.clone());
                }
                anyhow::bail!("No input for {name}.");
            }
            Mode::Test => {
                if let Some(input) = self.test_inputs.get(&format!("{name}/test")) {
                    return Ok(input.clone());
                }
                anyhow::bail!("No test for {name}.");
            }
        }
    }

    fn get_solution(&self, name: impl Into<String>) -> anyhow::Result<&Box<dyn PuzzleSolution>> {
        let name = name.into();
        if let Some(sol) = self.solutions.get(&name) {
            return Ok(sol);
        }
        anyhow::bail!("No solution for {name}.");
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
