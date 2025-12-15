//! 206. Reverse Linked Lists

use std::borrow::Borrow;

use super::*;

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

impl Solution {
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut head = head;
        let mut rev: Option<Box<ListNode>> = None;
        while head.is_some() {
            let mut next_head: Option<Box<ListNode>> = None;
            std::mem::swap(&mut head.as_mut().unwrap().next, &mut next_head);
            head.as_mut().unwrap().next = rev;
            rev = head;
            head = next_head;
        }
        rev
    }
}
