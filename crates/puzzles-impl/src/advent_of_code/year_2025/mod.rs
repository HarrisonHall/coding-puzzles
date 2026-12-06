// Year 2025.

use super::*;

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;
mod day_12;

pub fn register(fw: &mut Framework) {
    fw.register_aoc_solution(2025, 1, day_01::Sol);
    fw.register_aoc_solution(2025, 2, day_02::Sol);
    fw.register_aoc_solution(2025, 3, day_03::Sol);
    fw.register_aoc_solution(2025, 4, day_04::Sol);
    fw.register_aoc_solution(2025, 5, day_05::Sol);
    fw.register_aoc_solution(2025, 6, day_06::Sol);
    fw.register_aoc_solution(2025, 7, day_07::Sol);
    fw.register_aoc_solution(2025, 8, day_08::Sol);
    fw.register_aoc_solution(2025, 9, day_09::Sol);
    fw.register_aoc_solution(2025, 10, day_10::Sol);
    fw.register_aoc_solution(2025, 11, day_11::Sol);
    fw.register_aoc_solution(2025, 12, day_12::Sol);
}
