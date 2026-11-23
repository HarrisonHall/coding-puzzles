//! 542. 01 Matrix

#![allow(unused)]

use super::*;

const MAX_DISTANCE: i32 = i32::MAX;

fn get_val(mat: &Vec<Vec<i32>>, x: i32, y: i32) -> Option<i32> {
    let m = mat.len() as i32;
    let n = mat[0].len() as i32;

    if x < 0 || x >= m {
        return None;
    }
    if y < 0 || y >= n {
        return None;
    }

    return Some(mat[x as usize][y as usize]);
}

pub struct Solution;

impl PuzzleSolution for Solution {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        todo!()
    }
}

impl Solution {
    pub fn update_matrix(mat: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut distances = mat;
        let m = distances.len();
        let n = distances[0].len();
        for x in 0..m {
            for y in 0..n {
                if distances[x][y] != 0 {
                    distances[x][y] = MAX_DISTANCE;
                }
            }
        }
        Solution::update_matrix_bf(&mut distances);
        distances
    }

    fn update_matrix_bf(distances: &mut Vec<Vec<i32>>) -> () {
        let m = distances.len() as i32;
        let n = distances[0].len() as i32;

        let mut target = 0i32;
        let mut changes = true;
        while changes {
            changes = false;

            for x in 0..m {
                for y in 0..n {
                    let x = x as i32;
                    let y = y as i32;
                    if get_val(distances, x, y).unwrap() == target {
                        changes = true;
                        for x2 in -1i32..2i32 {
                            for y2 in -1i32..2i32 {
                                if x2 == 0 && y2 == 0 {
                                    continue;
                                }
                                if x2 != 0 && y2 != 0 {
                                    continue;
                                }
                                if let Some(current) = get_val(distances, x + x2, y + y2) {
                                    distances[(x + x2) as usize][(y + y2) as usize] =
                                        current.min(target + 1);
                                }
                            }
                        }
                    }
                }
            }

            target += 1;
        }
    }

    fn update_matrix_rec(
        mat: &mut Vec<Vec<i32>>,
        distances: &mut Vec<Vec<i32>>,
        x: usize,
        y: usize,
    ) -> () {
        let m = mat.len() as i32;
        let n = mat[0].len() as i32;

        // Base cases.
        if mat[x][y] == 0 {
            distances[x][y] = 0;
            return;
        }

        let mut shortest_distance = 0i32;
        for i in (-1i32..(1 + 1)).rev() {
            for j in (-1i32..1 + 1).rev() {
                // Don't count center.
                if i == 0 && j == 0 {
                    continue;
                }

                // Don't count corners.
                if i != 0 && j != 0 {
                    continue;
                }

                // Skip corners.
                let x2 = x as i32 + i;
                let y2 = y as i32 + j;
                if x2 < 0 || x2 >= m {
                    continue;
                }
                if y2 < 0 || y2 >= n {
                    continue;
                }
                let x2 = x2 as usize;
                let y2 = y2 as usize;

                // Compute distance if missing.
                if distances[x2][y2] == MAX_DISTANCE {
                    Solution::update_matrix_rec(mat, distances, x2, y2);
                }

                shortest_distance = shortest_distance.min(distances[x2][y2]);
            }
        }
        distances[x][y] = shortest_distance + 1;
    }
}
