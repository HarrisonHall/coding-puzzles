// Year 2025.

use super::*;

mod day_1;
mod day_10;
mod day_11;
mod day_12;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;
mod day_8;
mod day_9;

pub fn register(fw: &mut Framework) {
    fw.register_aoc_solution(2025, 1, day_1::Sol);
    fw.register_aoc_solution(2025, 2, day_2::Sol);
    fw.register_aoc_solution(2025, 3, day_3::Sol);
    fw.register_aoc_solution(2025, 4, day_4::Sol);
    fw.register_aoc_solution(2025, 5, day_5::Sol);
    fw.register_aoc_solution(2025, 6, day_6::Sol);
    fw.register_aoc_solution(2025, 7, day_7::Sol);
    fw.register_aoc_solution(2025, 8, day_8::Sol);
    fw.register_aoc_solution(2025, 9, day_9::Sol);
    fw.register_aoc_solution(2025, 10, day_10::Sol);
    fw.register_aoc_solution(2025, 11, day_11::Sol);
    fw.register_aoc_solution(2025, 12, day_12::Sol);
}
