//! 242. Valid Anagram

use super::*;

impl Solution {
    pub fn is_anagram1(s: String, t: String) -> bool {
        let mut set_s = std::collections::HashMap::<char, usize>::new();
        let mut set_t = std::collections::HashMap::<char, usize>::new();
        for c in s.chars() {
            if let Some(val) = set_s.get_mut(&c) {
                *val += 1;
            } else {
                set_s.insert(c, 1);
            }
        }
        for c in t.chars() {
            if let Some(val) = set_t.get_mut(&c) {
                *val += 1;
            } else {
                set_t.insert(c, 1);
            }
        }
        for c in s.chars() {
            let mut remove: bool = false;
            if let Some(val) = set_t.get_mut(&c) {
                *val -= 1;
                if *val == 0 {
                    remove = true;
                }
            } else {
                return false;
            }
            if remove {
                set_t.remove(&c);
            }
        }
        for c in t.chars() {
            let mut remove: bool = false;
            if let Some(val) = set_s.get_mut(&c) {
                *val -= 1;
                if *val == 0 {
                    remove = true;
                }
            } else {
                return false;
            }
            if remove {
                set_s.remove(&c);
            }
        }
        set_s.len() + set_t.len() == 0
    }

    pub fn is_anagram2(s: String, t: String) -> bool {
        let mut set = std::collections::HashMap::<char, usize>::new();
        for c in s.chars() {
            if let Some(val) = set.get_mut(&c) {
                *val += 1;
            } else {
                set.insert(c, 1);
            }
        }
        for c in t.chars() {
            let delete: bool;
            if let Some(val) = set.get_mut(&c) {
                *val -= 1;
                delete = *val == 0;
            } else {
                return false;
            }
            if delete {
                set.remove(&c);
            }
        }
        set.len() == 0
    }

    pub fn is_anagram3(s: String, t: String) -> bool {
        // NOTE: Could just sort both and compare strings -\_O_/-
        false
    }
}
