//! 543. Diameter of Binary Tree

use super::*;

// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

use std::cell::RefCell;
use std::rc::Rc;
impl Solution {
    pub fn diameter_of_binary_tree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn depth_and_diameter(node: &Option<Rc<RefCell<TreeNode>>>) -> (usize, usize) {
            match node {
                Some(node) => {
                    let (ldepth, ldiam) = depth_and_diameter(&node.borrow().left);
                    let (rdepth, rdiam) = depth_and_diameter(&node.borrow().right);
                    let mut additional_diam = 0;
                    if node.borrow().left.is_some() {
                        additional_diam += 1;
                    }
                    if node.borrow().right.is_some() {
                        additional_diam += 1;
                    }
                    let depth = *[ldepth, rdepth].iter().max().unwrap()
                        + if additional_diam > 0 { 1 } else { 0 };
                    let diam = *[ldiam, rdiam, ldepth + rdepth + additional_diam]
                        .iter()
                        .max()
                        .unwrap();
                    (depth, diam)
                }
                None => (0, 0),
            }
        }
        (depth_and_diameter(&root).1) as i32
    }
}
