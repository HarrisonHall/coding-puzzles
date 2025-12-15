//! 278. First Bad Version

use super::*;

impl Solution {
    fn isBadVersion(&self, version: i32) -> bool {
        // todo!()
        version >= 1702766719
    }

    /// Just a binary search where lower bound starts at zero.
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let mut lower: i32 = 0;
        let mut higher: i32 = n;
        loop {
            if lower == higher {
                return lower;
            }
            if lower + 1 == higher {
                if self.isBadVersion(lower) {
                    return lower;
                }
                return higher;
            }
            let middle: i32 = lower + ((higher - lower) / 2); // Watch for overflow?
            if self.isBadVersion(middle) {
                higher = middle;
            } else {
                lower = middle;
            }
        }
        // -1
    }
}
