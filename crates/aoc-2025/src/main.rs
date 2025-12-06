//! AOC 2025.

use std::collections::HashMap;

#[allow(unused)]
use anyhow::{Error, Result, bail};

mod day_1;
mod day_2;
mod day_3;
mod day_4;

#[derive(rust_embed::Embed)]
#[folder = "inputs/"]
pub struct Inputs;

impl Inputs {
    pub fn read_input(day: u8, name: &str) -> Result<String> {
        let filename = format!("day{day}/{name}");
        match Inputs::get(&filename) {
            Some(f) => match str::from_utf8(&f.data) {
                Ok(s) => Ok(String::from(s)),
                Err(e) => bail!("Could not convert input: {e}"),
            },
            None => bail!("Could not find file {filename}"),
        }
    }
}

fn main() -> Result<()> {
    println!("AOC 2025");

    // day_1::day_1()?;
    // day_2::day_2()?;
    // day_3::day_3()?;
    day_4::day_4()?;

    Ok(())
}
