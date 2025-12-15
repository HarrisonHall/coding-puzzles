//! 217. Contains Duplicates

use super::*;

impl Solution {
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        let mut counts = std::collections::HashSet::<i32>::new();
        for num in nums.iter() {
            if !counts.insert(*num) {
                return true;
            }
        }
        false
    }
}
