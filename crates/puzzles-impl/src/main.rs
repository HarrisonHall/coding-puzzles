//! Puzzle solutions.

#[allow(unused)]
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[allow(unused)]
use anyhow::{Error, Result, anyhow, bail};
use regex::Regex;

use puzzles_framework::prelude::*;

mod advent_of_code;
mod leetcode;

#[derive(rust_embed::Embed)]
#[allow_missing = true]
#[folder = "inputs/"]
pub struct Inputs;

fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;

    let mut fw = Framework::new();
    fw.register_embedded_inputs(&Inputs);
    leetcode::register(&mut fw);
    advent_of_code::register(&mut fw);

    let res = fw.cli();
    if let Err(e) = res {
        log::error!("Failed to get solution: {e}");
        std::process::exit(1);
    }

    Ok(())
}
