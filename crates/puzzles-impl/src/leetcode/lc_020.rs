//! 20. Valid Parentheses

#![allow(unused)]

use super::*;

use std::collections::VecDeque;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        todo!()
    }
}

impl Sol {
    pub fn is_valid(s: String) -> bool {
        let mut q = VecDeque::<char>::new();
        let default_char: char = '\0';
        for c in s.chars() {
            match c {
                '}' => {
                    if *q.front().unwrap_or(&default_char) == '{' {
                        q.pop_front();
                        continue;
                    }
                    return false;
                }
                ']' => {
                    if *q.front().unwrap_or(&default_char) == '[' {
                        q.pop_front();
                        continue;
                    }
                    return false;
                }
                ')' => {
                    if *q.front().unwrap_or(&default_char) == '(' {
                        q.pop_front();
                        continue;
                    }
                    return false;
                }
                _ => {
                    q.push_front(c);
                }
            };
        }
        q.len() == 0
    }
}
