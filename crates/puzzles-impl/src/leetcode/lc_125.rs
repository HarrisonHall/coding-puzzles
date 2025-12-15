//! 125. Valid Palindrome

use super::*;

use std::collections::VecDeque;

impl Solution {
    pub fn is_palindrome1(s: String) -> bool {
        let s: String = s
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        let mut q = VecDeque::<char>::new();
        let middle_idx: Option<usize> = if s.len() % 2 == 0 {
            None
        } else {
            Some(s.len() / 2)
        };
        let pop_idx = if let Some(middle) = middle_idx {
            middle + 1
        } else {
            s.len() / 2
        };
        for (i, s) in s.chars().enumerate() {
            if let Some(middle) = middle_idx {
                if middle == i {
                    continue;
                }
            }
            if i >= pop_idx {
                if let Some(front) = q.front() {
                    if *front == s {
                        q.pop_front();
                    } else {
                        return false;
                    }
                    continue;
                }
                return false;
            }
            q.push_front(s);
        }
        q.len() == 0
    }
    pub fn is_palindrome2(s: String) -> bool {
        let s: String = s
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        if s.len() == 0 {
            return true;
        }
        let mut left_idx: usize = 0;
        let mut right_idx: usize = s.len() - 1;
        while left_idx < right_idx {
            if s[left_idx..left_idx + 1] != s[right_idx..right_idx + 1] {
                return false;
            }
            left_idx += 1;
            right_idx -= 1;
        }
        true
    }
}
