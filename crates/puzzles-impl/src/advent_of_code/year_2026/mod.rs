// Year 2026.

use super::*;

mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod day_5;

pub fn register(fw: &mut Framework) {
    fw.register_aoc_solution(2026, 1, day_1::Sol);
    fw.register_aoc_solution(2026, 2, day_2::Sol);
    fw.register_aoc_solution(2026, 3, day_3::Sol);
    fw.register_aoc_solution(2026, 4, day_4::Sol);
    fw.register_aoc_solution(2026, 5, day_5::Sol);
}
