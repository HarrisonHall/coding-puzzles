// Year 2024.

use super::*;

mod day_1;
mod day_2;

pub fn register(fw: &mut Framework) {
    fw.register_solution(2024, 1, day_1::Sol);
    fw.register_solution(2024, 2, day_2::Sol);
}
