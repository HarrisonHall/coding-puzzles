// Year 2025.

use super::*;

mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;

pub fn register(fw: &mut Framework) {
    fw.register_solution(2025, 1, day_1::Sol);
    fw.register_solution(2025, 2, day_2::Sol);
    fw.register_solution(2025, 3, day_3::Sol);
    fw.register_solution(2025, 4, day_4::Sol);
    fw.register_solution(2025, 5, day_5::Sol);
    fw.register_solution(2025, 6, day_6::Sol);
    fw.register_solution(2025, 7, day_7::Sol);
}
