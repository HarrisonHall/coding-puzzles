//! 169. Majority Element

use super::*;

impl Solution {
    /// Hashmap solution was too straightfoward. The "Boyer-Moore"
    /// voting algorithm's motivation is this: we're just finding
    /// the start num in a string of nums where the start is the
    /// majority element. When count goes to zero, we switch to
    /// the next string, as the previous has the same number of majority
    /// and minority elements. Who woulda thought.
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut count = 0;
        let mut majority = 0;
        for num in nums {
            if count == 0 {
                majority = num;
            }
            if num == majority {
                count += 1;
            } else {
                count -= 1;
            }
        }
        majority
    }
}
