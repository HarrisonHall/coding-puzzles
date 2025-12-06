//! Day 1.

#![allow(unused)]

use super::*;

pub struct Sol;

impl Solution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut total: u64 = 0;
        for line in input.split("\n") {
            let s = Scanner::new(line);
            println!("s: {s:?}");
            total += s.max_joltage();
        }

        println!("Total: {}", total);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut total: u64 = 0;
        for line in input.split("\n") {
            let s = Scanner::new(line);
            println!("s: {s:?}");
            total += s.max_n_joltage(12);
        }

        println!("Total: {}", total);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Scanner {
    value: String,
}

impl Scanner {
    fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    fn max_joltage(&self) -> u64 {
        if self.value.len() <= 1 {
            return 0;
        }

        let chars: Vec<u64> = self
            .value
            .chars()
            .map(|c| match c.to_digit(10) {
                Some(d) => d as u64,
                None => panic!("`{c}` is not a digit!"),
            })
            .collect();
        let mut max: u64 = 0;
        for i in 0..(chars.len() - 1) {
            for j in i + 1..chars.len() {
                let joltage = chars[i] * 10 + chars[j];
                if joltage > max {
                    max = joltage;
                }
            }
        }

        max
    }

    fn max_n_joltage(&self, n: usize) -> u64 {
        if self.value.len() <= 1 {
            return 0;
        }

        let chars: Vec<u64> = self
            .value
            .chars()
            .map(|c| match c.to_digit(10) {
                Some(d) => d as u64,
                None => panic!("`{c}` is not a digit!"),
            })
            .collect();

        // max
        Scanner::max_n_joltage_internal(&chars, n)
    }

    fn max_n_joltage_internal(buf: &[u64], n: usize) -> u64 {
        // println!("Checking: {buf:?} n={n}");
        if n == 0 {
            return 0;
        }
        if buf.len() < n {
            return 0;
        }

        let mut max: u64 = 0;
        let mut max_tried: u64 = 0;
        for i in 0..buf.len() {
            if buf[i..].len() < n {
                break;
            }
            if buf[i] <= max_tried {
                continue;
            }

            let joltage = (buf[i] as u64 * 10u64.pow(n as u32 - 1))
                + Scanner::max_n_joltage_internal(&buf[i + 1..], n - 1);
            if joltage > max {
                max = joltage;
                max_tried = buf[i];
            }
        }

        // println!("Max n={n} max={max} buf={buf:?}");
        max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_input() -> Result<()> {
    //     let input = Inputs::read_input(3, "test_input")?;

    //     let mut total: u64 = 0;
    //     for line in input.split("\n") {
    //         let s = Scanner::new(line);
    //         println!("s: {s:?}");
    //         let j = s.max_n_joltage(12);
    //         total += j;
    //         println!("Max: {total}");
    //         // break;
    //     }

    //     println!("Total: {}", total);
    //     Ok(())
    // }
}
