//! 226. Invert Binary Tree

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
    pub fn invert_tree(mut root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        if let Some(root) = root.as_mut() {
            let mut r = root.borrow_mut();
            let mut left = std::mem::replace(&mut r.left, None);
            left = Solution::invert_tree(left);
            let mut right = std::mem::replace(&mut r.right, None);
            right = Solution::invert_tree(right);
            r.left = right;
            r.right = left;
        }
        root
    }
}
