// Year 2024.

use super::*;

mod day_1;
mod day_2;
mod day_3;

pub fn register(fw: &mut Framework) {
    fw.register_aoc_solution(2024, 1, day_1::Sol);
    fw.register_aoc_solution(2024, 2, day_2::Sol);
    fw.register_aoc_solution(2024, 3, day_3::Sol);
}
