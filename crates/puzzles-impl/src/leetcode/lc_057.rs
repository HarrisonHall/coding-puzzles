//! 67. Add Binary

#![allow(unused)]

use super::*;

pub struct Solution;

impl PuzzleSolution for Solution {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        todo!()
    }
}

impl Solution {
    pub fn insert(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {
        // Base case.
        if intervals.len() == 0 {
            return vec![new_interval];
        }

        let mut intervals = intervals;
        let sol = Solution::find_index_linear(&intervals, &new_interval);
        if sol.is_none() {
            intervals.insert(0, new_interval);
            return intervals;
        }
        let (l, r) = sol.unwrap();
        let (l, r) = (l as usize, r as usize);

        if new_interval[0] <= intervals[l][1] && new_interval[1] <= intervals[r][1] {
            let lmin = intervals[l][0].min(new_interval[0]);
            let rmax = intervals[r][1].max(new_interval[1]);

            for _ in l..(r + 1) {
                intervals.remove(l);
            }
            intervals.insert(l, vec![lmin, rmax]);
        } else if new_interval[0] <= intervals[l][1] {
            // Merge left.
            let lmin = intervals[l][0].min(new_interval[0]);
            let rmax = new_interval[1];
            for _ in l..(r) {
                intervals.remove(l);
            }
            intervals[l] = vec![lmin, rmax];
            // intervals.insert(l + 1, vec![lmin, rmax]);
        } else if new_interval[1] <= intervals[r][1] {
            // Merge right.
            let lmin = new_interval[0];
            let rmax = intervals[r][1].max(new_interval[1]);
            for _ in (l + 1)..(r) {
                intervals.remove(l + 1);
            }
            intervals[l + 1] = vec![lmin, rmax];
            // intervals.insert(l + 1, vec![lmin, rmax]);
        } else {
            // Insert.
            intervals.insert(l + 1, new_interval);
        }

        intervals
    }

    pub fn find_index_linear(intervals: &Vec<Vec<i32>>, interval: &Vec<i32>) -> Option<(i32, i32)> {
        let mut l = 0usize;
        let mut r = 0usize;
        if interval[0] < intervals[0][0] && interval[1] < intervals[0][0] {
            return None;
        }

        for (i, other) in intervals.iter().enumerate() {
            if interval[0] >= other[0] {
                l = i;
            }
            if interval[1] >= other[0] {
                r = i;
            }
        }
        Some((l as i32, r as i32))
    }

    pub fn find_index_left(intervals: &Vec<Vec<i32>>, left: i32) -> usize {
        let mut l = 0usize;
        let mut r = intervals.len() - 1;
        while l <= r {
            let m = l + ((r - 1) / 2);

            // If in interval, return.
            if intervals[m][0] <= left && intervals[m][1] >= left {
                return m;
            }

            if left < intervals[m][0] {
                r = m - 1;
            } else if left > intervals[m][1] {
                l = m + 1;
            } else {
                return m;
            }
        }

        todo!()
    }

    pub fn find_index_right(intervals: &Vec<Vec<i32>>, left: i32) -> usize {
        todo!()
    }
}
