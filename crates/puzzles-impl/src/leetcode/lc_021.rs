//! 21. Merge Two Sorted Lists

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
    pub fn merge_two_lists(
        mut list1: Option<Box<ListNode>>,
        mut list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut head: Option<Box<ListNode>> = None;
        let mut tail: &mut Option<Box<ListNode>> = &mut head;
        loop {
            if let Some(_) = tail {
                tail = &mut tail.as_mut().unwrap().next;
            }
            match (&list1, &list2) {
                (Some(_), Some(_)) => {
                    if list1.as_ref().unwrap().val < list2.as_ref().unwrap().val {
                        let mut next_list1 = None;
                        std::mem::swap(&mut list1.as_mut().unwrap().next, &mut next_list1);
                        *tail = list1;
                        list1 = next_list1;
                    } else {
                        let mut next_list2 = None;
                        std::mem::swap(&mut list2.as_mut().unwrap().next, &mut next_list2);
                        *tail = list2;
                        list2 = next_list2;
                    }
                }
                (Some(_), None) => {
                    *tail = list1;
                    break;
                }
                (None, Some(_)) => {
                    *tail = list2;
                    break;
                }
                _ => break,
            }
        }
        head
    }
}
