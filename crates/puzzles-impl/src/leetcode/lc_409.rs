//! 409. Longest Palindrome

use super::*;

impl Solution {
    /// Realistically, we just need to find the count of each
    /// letter, count numbers of pairs and add 1 if there are
    /// any odd.
    pub fn longest_palindrome(s: String) -> i32 {
        // NOTE: For memory reasons, we can use a static array of size 128
        // since s is made of ascii characters.
        let mut counts = std::collections::HashMap::<char, usize>::new();
        for c in s.chars() {
            if let Some(count) = counts.get_mut(&c) {
                *count += 1;
            } else {
                counts.insert(c, 1);
            }
        }
        let mut extra_add: usize = 0;
        let mut length: usize = 0;
        for count in counts.values() {
            if count % 2 == 0 {
                length += count;
            } else {
                length += count - 1;
                if extra_add == 0 {
                    extra_add = 1;
                }
            }
        }
        (length + extra_add) as i32
    }
}
