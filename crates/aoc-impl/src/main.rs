//! AOC 2025.

use std::collections::{HashMap, HashSet};

#[allow(unused)]
use anyhow::{Error, Result, anyhow, bail};

use aoc_framework::prelude::*;

mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;

#[derive(rust_embed::Embed)]
#[folder = "inputs/"]
pub struct Inputs;

fn main() -> Result<()> {
    let mut fw = Framework::new();
    fw.register_embedded_inputs(&Inputs);
    fw.register_solution(2025, 1, day_1::Sol);
    fw.register_solution(2025, 2, day_2::Sol);
    fw.register_solution(2025, 3, day_3::Sol);
    fw.register_solution(2025, 4, day_4::Sol);
    fw.register_solution(2025, 5, day_5::Sol);
    fw.register_solution(2025, 6, day_6::Sol);
    fw.register_solution(2025, 7, day_7::Sol);

    let res = fw.cli();
    if let Err(e) = res {
        log::error!("Failed to get solution: {e}");
        std::process::exit(1);
    }

    Ok(())
}
