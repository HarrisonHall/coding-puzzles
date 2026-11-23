//! Advent-of-code solutions.

use super::*;

mod year_2024;
mod year_2025;
mod year_2026;

pub fn register(fw: &mut Framework) {
    year_2024::register(fw);
    year_2025::register(fw);
    year_2026::register(fw);
}
