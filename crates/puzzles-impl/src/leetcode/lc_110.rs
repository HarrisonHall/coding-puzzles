//! 110. Balanced Binary Trees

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
    /// NOTE: This worked on the first try! **AND** This is the optimized solution,
    /// surprising!
    pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn depth_balanced(node: &Option<Rc<RefCell<TreeNode>>>, depth: usize) -> Result<usize, ()> {
            if node.is_none() {
                return Ok(depth);
            }
            let node = node.as_ref().unwrap().borrow();
            let left_balance = depth_balanced(&node.left, depth + 1);
            if left_balance.is_err() {
                return Err(());
            }
            let right_balance = depth_balanced(&node.right, depth + 1);
            if right_balance.is_err() {
                return Err(());
            }
            if let (Ok(l_depth), Ok(r_depth)) = (left_balance, right_balance) {
                if l_depth.abs_diff(r_depth) <= 1 {
                    return Ok(l_depth.max(r_depth));
                }
            }
            Err(())
        }
        if root.is_none() {
            return true;
        }
        depth_balanced(&root, 0).is_ok()
    }
}
