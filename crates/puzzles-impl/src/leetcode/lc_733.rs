//! 733. Flood Fill

use super::*;

impl Solution {
    pub fn flood_fill1(mut image: Vec<Vec<i32>>, sr: i32, sc: i32, color: i32) -> Vec<Vec<i32>> {
        let original: i32 = image[sr as usize][sc as usize];
        fn fill(image: &mut Vec<Vec<i32>>, sr: usize, sc: usize, color: i32, original: i32) {
            if image[sr][sc] != original {
                return;
            }
            image[sr][sc] = color;
            if sr > 0 {
                if image[sr - 1][sc] != color {
                    fill(image, sr - 1, sc, color, original);
                }
            }
            if sr < image.len() - 1 {
                if image[sr + 1][sc] != color {
                    fill(image, sr + 1, sc, color, original);
                }
            }
            if sc > 0 {
                if image[sr][sc - 1] != color {
                    fill(image, sr, sc - 1, color, original);
                }
            }
            if sc < image[sr].len() - 1 {
                if image[sr][sc + 1] != color {
                    fill(image, sr, sc + 1, color, original);
                }
            }
        }
        fill(&mut image, sr as usize, sc as usize, color, original);
        image
    }
}
