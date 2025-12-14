//! AOC 2025.

use std::collections::{HashMap, HashSet};

#[allow(unused)]
use anyhow::{Error, Result, anyhow, bail};

use puzzles_framework::prelude::*;

mod year_2024;
mod year_2025;

#[derive(rust_embed::Embed)]
#[allow_missing = true]
#[folder = "inputs/"]
pub struct Inputs;

fn main() -> Result<()> {
    let mut fw = Framework::new();
    fw.register_embedded_inputs(&Inputs);
    year_2024::register(&mut fw);
    year_2025::register(&mut fw);

    let res = fw.cli();
    if let Err(e) = res {
        log::error!("Failed to get solution: {e}");
        std::process::exit(1);
    }

    Ok(())
}
