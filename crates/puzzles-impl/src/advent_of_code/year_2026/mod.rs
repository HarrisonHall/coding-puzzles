// Year 2026.

use super::*;

mod day_1;

pub fn register(fw: &mut Framework) {
    fw.register_aoc_solution(2026, 1, day_1::Sol);
}
