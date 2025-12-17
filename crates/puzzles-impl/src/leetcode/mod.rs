//! Leetcode solutions.

use super::{PuzzleSolution, *};

mod lc_001;
mod lc_002;
mod lc_003;
mod lc_020;
mod lc_021;
mod lc_023;
// mod lc_053;
mod lc_057;
// mod lc_067;
// mod lc_070;
// mod lc_104;
// mod lc_110;
// mod lc_121;
// mod lc_125;
// mod lc_169;
// mod lc_206;
// mod lc_217;
// mod lc_226;
// mod lc_232;
// mod lc_235;
// mod lc_242;
// mod lc_278;
// mod lc_383;
// mod lc_409;
mod lc_542;
// mod lc_543;
// mod lc_704;
// mod lc_733;
mod lc_876;

pub fn register(fw: &mut Framework) {
    fw.register_leetcode_solution(001, lc_001::Sol);
    fw.register_leetcode_solution(002, lc_002::Sol);
    fw.register_leetcode_solution(003, lc_003::Sol);
    fw.register_leetcode_solution(020, lc_020::Sol);
    fw.register_leetcode_solution(021, lc_021::Sol);
    fw.register_leetcode_solution(023, lc_023::Sol);
    // fw.register_leetcode_solution(053, lc_053::Sol);
    fw.register_leetcode_solution(057, lc_057::Solution);
    // fw.register_leetcode_solution(067, lc_067::Sol);
    // fw.register_leetcode_solution(070, lc_070::Sol);
    // fw.register_leetcode_solution(104, lc_104::Sol);
    // fw.register_leetcode_solution(110, lc_110::Sol);
    // fw.register_leetcode_solution(121, lc_121::Sol);
    // fw.register_leetcode_solution(125, lc_125::Sol);
    // fw.register_leetcode_solution(169, lc_169::Sol);
    // fw.register_leetcode_solution(206, lc_206::Sol);
    // fw.register_leetcode_solution(217, lc_217::Sol);
    // fw.register_leetcode_solution(226, lc_226::Sol);
    // fw.register_leetcode_solution(232, lc_232::Sol);
    // fw.register_leetcode_solution(235, lc_235::Sol);
    // fw.register_leetcode_solution(242, lc_242::Sol);
    // fw.register_leetcode_solution(278, lc_278::Sol);
    // fw.register_leetcode_solution(383, lc_383::Sol);
    // fw.register_leetcode_solution(409, lc_409::Sol);
    fw.register_leetcode_solution(542, lc_542::Solution);
    // fw.register_leetcode_solution(543, lc_543::Sol);
    // fw.register_leetcode_solution(704, lc_704::Sol);
    // fw.register_leetcode_solution(733, lc_733::Sol);
    fw.register_leetcode_solution(876, lc_876::Sol);
}
