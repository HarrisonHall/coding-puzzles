//! 23. Merge K Sorted Lists

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        todo!()
    }
}

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

impl Sol {
    pub fn merge_k_lists(mut lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        let mut sorted: Option<Box<ListNode>> = None;
        while sorted.is_none() {
            sorted = if let Some(last) = lists.pop() {
                last
            } else {
                return None;
            };
        }
        for list in lists.into_iter() {
            if list.is_none() {
                continue;
            }
            let list = list.unwrap();
            let sorted_ptr: &mut Option<Box<ListNode>> = &mut sorted;
            todo!()
        }
        sorted
    }
}
