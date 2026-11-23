//! 3. Longest Substring Without Repeating Characters

#![allow(unused)]

use super::*;

use std::collections::HashMap;
use std::collections::HashSet;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        todo!()
    }
}

impl Sol {
    pub fn length_of_longest_substring1(s: String) -> i32 {
        let s = s.as_bytes();
        let mut longest: usize = 0;
        for i in 0..s.len() {
            let mut set = HashSet::<u8>::new();
            set.insert(s[i]);
            for j in i + 1..s.len() {
                if set.contains(&s[j]) {
                    break;
                }
                set.insert(s[j]);
            }
            if set.len() > longest {
                longest = set.len();
            }
            //if longest >= s.len() - (i + 1) {
            //    break;
            //}
        }
        longest as i32
    }

    pub fn length_of_longest_substring2(s: String) -> i32 {
        let s = s.as_bytes();
        let mut longest: usize = 0;
        let mut map = HashMap::<u8, usize>::new(); // map char to index
        let mut rev_map = HashMap::<usize, u8>::new(); // map index to char
        let mut i: usize = 0;
        loop {
            if i >= s.len() {
                if map.len() > longest {
                    longest = map.len();
                }
                break;
            }
            if map.contains_key(&s[i]) {
                if map.len() > longest {
                    longest = map.len();
                }
                let mut other_idx = *map.get(&s[i]).unwrap();
                while let Some(chr) = rev_map.get(&other_idx) {
                    map.remove(chr);
                    rev_map.remove(&other_idx);
                    if other_idx == 0 {
                        break;
                    };
                    other_idx -= 1;
                }
            }
            map.insert(s[i], i);
            rev_map.insert(i, s[i]);
            i += 1;
        }
        longest as i32
    }
}
