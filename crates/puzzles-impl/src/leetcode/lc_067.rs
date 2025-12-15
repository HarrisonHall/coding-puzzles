//! 67. Add Binary

use super::*;

impl Solution {
    pub fn add_binary(a: String, b: String) -> String {
        let mut sum = String::new();
        let mut carryover: u8 = 0;
        let mut i: usize = 0;
        loop {
            // Parse
            let ac: u8 = if i < a.len() {
                if a[a.len() - i - 1..a.len() - i] == *"1" {
                    1
                } else {
                    0
                }
            } else {
                0
            };
            let bc: u8 = if i < b.len() {
                if b[b.len() - i - 1..b.len() - i] == *"1" {
                    1
                } else {
                    0
                }
            } else {
                0
            };
            // Math
            let total = carryover + ac + bc;
            if total == 3 {
                carryover = 1;
                sum.push('1');
            } else if total == 2 {
                carryover = 1;
                sum.push('0');
            } else if total == 1 {
                carryover = 0;
                sum.push('1');
            } else if total == 0 {
                carryover = 0;
                sum.push('0');
            }
            // Next
            i += 1;
            if i >= a.len() && i >= b.len() && carryover == 0 {
                break;
            }
        }
        sum.chars().rev().collect()
    }
}
