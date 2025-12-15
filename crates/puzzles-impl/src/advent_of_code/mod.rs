//! Advent-of-code solutions.

use super::*;

mod year_2024;
mod year_2025;

pub fn register(fw: &mut Framework) {
    year_2024::register(fw);
    year_2025::register(fw);
}
