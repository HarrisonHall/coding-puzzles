//! 121. Best Time to Buy and Sell Stock

use super::*;

impl Solution {
    /// This is just a largest difference problem. AKA smallest value before
    /// largest value.
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        // Plan: Forward iterate, tracking smallest and calculating
        let mut smallest: i32 = i32::MAX;
        let mut profit: i32 = 0;
        for price in prices {
            if price < smallest {
                smallest = price;
                continue;
            }
            if price - smallest > profit {
                profit = price - smallest;
            }
        }
        profit
    }
}
