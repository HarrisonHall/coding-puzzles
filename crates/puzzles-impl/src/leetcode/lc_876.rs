//! 876. Middle of the Linked List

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
    pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut head = head;
        // NOTE: Apparently not possible to do safely since we aren't using RefCells
        // let mut slow_pointer: &Option<Box<ListNode>> = &mut head;
        // let mut fast_pointer: &Option<Box<ListNode>> = &head;
        // while fast_pointer.is_some() {
        //     fast_pointer = &fast_pointer.as_ref().unwrap().next;
        //     slow_pointer = &slow_pointer.as_ref().unwrap().next;
        //     if fast_pointer.is_none() {
        //         break;
        //     }
        //     fast_pointer = &fast_pointer.as_ref().unwrap().next;
        // }
        // std::mem::swap(slow_pointer, &mut head);
        // head
        unsafe {
            let mut slow: *mut Option<Box<ListNode>> = &mut head;
            let mut fast: *mut Option<Box<ListNode>> = &mut head;
            while (*fast).is_some() {
                fast = &mut (*fast).as_mut().unwrap().next;
                if (*fast).is_none() {
                    break;
                }
                slow = &mut (*slow).as_mut().unwrap().next;
                fast = &mut (*fast).as_mut().unwrap().next;
            }
            std::mem::swap(&mut head, &mut *slow);
            return head;
        }
    }
}
