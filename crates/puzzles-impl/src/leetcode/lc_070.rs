//! 70. Climbing Stairs

use super::*;

/// Let's do some thinking. If we're on stair n, we can only get to stair n+1
/// in 1 more way, but we have 2 options if we're on n-1.
/// n = 1, 1 (1)
/// n = 2, 2 (1.1, 2)
/// n = 3, 3 (1.1.1, 1.2, 2.1)
/// n = 4, 5 (2.2, 2.1.1, 1.2.1, 1.1.2, 1.1.1.1)
/// n = 5, 8? (2.2.1, 2.1.2, 2.1.1.1, 1.2.2, 1.2.1.1, 1.1.2.1, 1.1.1.2, 1.1.1.1)
/// DP: reach n is n-1 + n-2

/// Sol...
impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        if n == 1 {
            return 1;
        }
        let mut sols: Vec<i32> = Vec::with_capacity(n as usize);
        sols.push(1);
        sols.push(2);
        for i in 2..(n as usize) {
            sols.push(sols[i - 2] + sols[i - 1]);
        }
        sols[sols.len() - 1]
    }
}
