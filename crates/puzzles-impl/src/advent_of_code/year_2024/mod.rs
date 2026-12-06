// Year 2024.

use super::*;

mod day_01;
mod day_02;
mod day_03;

pub fn register(fw: &mut Framework) {
    fw.register_aoc_solution(2024, 1, day_01::Sol);
    fw.register_aoc_solution(2024, 2, day_02::Sol);
    fw.register_aoc_solution(2024, 3, day_03::Sol);
}
