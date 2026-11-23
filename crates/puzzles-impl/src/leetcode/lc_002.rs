//! 2. Add Two Numbers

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
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let zero = Box::new(ListNode::new(0));
        let mut sum = Some(Box::new(ListNode::new(0)));
        let mut current_sum = &mut sum;
        let mut current_l1 = &l1;
        let mut current_l2 = &l2;
        loop {
            // Add val
            let val: i32 = current_sum.as_ref().unwrap_or(&zero).val
                + current_l1.as_ref().unwrap_or(&zero).val
                + current_l2.as_ref().unwrap_or(&zero).val;
            let ones = val % 10;
            let tens = (val - ones) / 10;
            current_sum.as_mut().unwrap().val = ones;
            // Increment
            if let Some(ln) = current_l1 {
                current_l1 = &ln.next;
            }
            if let Some(ln) = current_l2 {
                current_l2 = &ln.next;
            }
            // Place & continue
            if tens > 0 {
                current_sum.as_mut().unwrap().next = Some(Box::new(ListNode::new(tens)));
                current_sum = &mut current_sum.as_mut().unwrap().next;
                continue;
            }
            if let (None, None) = (current_l1, current_l2) {
                break;
            }
            current_sum.as_mut().unwrap().next = Some(Box::new(ListNode::new(0)));
            current_sum = &mut current_sum.as_mut().unwrap().next;
        }
        sum
    }
}
