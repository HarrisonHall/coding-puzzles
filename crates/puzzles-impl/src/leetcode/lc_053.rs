//! 53. Maximum Subarray

use super::*;

impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let mut current: i32 = nums[0];
        let mut max: i32 = current;
        for num in &nums[1..] {
            let num = *num;
            current = num.max(current + num);
            max = max.max(current);
            if current < 0 {
                current = 0
            }
        }
        max
    }
}
