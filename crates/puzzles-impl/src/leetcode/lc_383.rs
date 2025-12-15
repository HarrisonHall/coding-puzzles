//! 383. Ransom Node

use super::*;

impl Solution {
    /// This is just the anagram problem again...
    pub fn can_construct(ransom_note: String, magazine: String) -> bool {
        if magazine.len() < ransom_note.len() {
            return false;
        }
        let mut letters = std::collections::HashMap::<char, usize>::new();
        for c in magazine.chars() {
            if let Some(count) = letters.get_mut(&c) {
                *count += 1;
            } else {
                letters.insert(c, 1);
            }
        }
        for c in ransom_note.chars() {
            if let Some(count) = letters.get_mut(&c) {
                if *count == 0 {
                    return false;
                }
                *count -= 1;
            } else {
                return false;
            }
        }
        true
    }
}
