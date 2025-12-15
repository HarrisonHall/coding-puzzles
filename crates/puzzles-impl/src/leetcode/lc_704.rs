//! 704. Binary Search

use super::*;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut lower_idx: usize = 0;
        let mut higher_idx: usize = nums.len() - 1;
        let mut current_idx = (higher_idx + lower_idx) / 2;
        while nums[current_idx] != target && lower_idx != higher_idx {
            if nums[current_idx] > target {
                if higher_idx == current_idx {
                    break;
                }
                higher_idx = current_idx;
            } else {
                if lower_idx == current_idx {
                    break;
                }
                lower_idx = current_idx;
            }
            current_idx = (higher_idx + lower_idx) / 2;
        }
        if nums[current_idx] == target {
            return current_idx as i32;
        }
        if nums[higher_idx] == target {
            return higher_idx as i32;
        }
        if nums[lower_idx] == target {
            return lower_idx as i32;
        }
        -1
    }
}
