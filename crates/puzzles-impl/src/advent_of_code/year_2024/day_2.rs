//! Day 2.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut r = Reports::try_from(input)?;
        log::info!("Safe: {}", r.total_safe());
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut r = Reports::try_from(input)?;
        log::info!("Mostly safe: {}", r.total_mostly_safe());
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Reports {
    reports: Vec<Report>,
}

impl Reports {
    fn total_safe(&self) -> u64 {
        self.reports
            .iter()
            .fold(0u64, |tot, r| tot + if r.is_safe() { 1 } else { 0 })
    }
    fn total_mostly_safe(&mut self) -> u64 {
        self.reports
            .iter_mut()
            .fold(0u64, |tot, r| tot + if r.is_mostly_safe() { 1 } else { 0 })
    }
}

impl Default for Reports {
    fn default() -> Self {
        Self {
            reports: Vec::new(),
        }
    }
}

impl TryFrom<&str> for Reports {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut reports = Self::default();

        for (line) in value.split("\n") {
            if line.len() == 0 {
                continue;
            }

            let r = Report::try_from(line)?;
            reports.reports.push(r);
        }

        Ok(reports)
    }
}

#[derive(Debug, Clone)]
struct Report {
    nums: Vec<u64>,
}

impl Report {
    fn is_safe(&self) -> bool {
        if self.nums.len() < 2 {
            log::error!("Invalid report assumption!");
            return false;
        }

        let dir = Direction::from(self.nums[0], self.nums[1]);

        for i in 0..(self.nums.len() - 1) {
            if !dir.holds(self.nums[i], self.nums[i + 1]) {
                return false;
            }
        }

        log::debug!("Holds: {:?}", self);

        true
    }

    fn is_mostly_safe(&mut self) -> bool {
        for i in 0..self.nums.len() {
            if self.is_mostly_safe_without_idx(i) {
                return true;
            }
        }

        false
    }

    fn is_mostly_safe_without_idx(&mut self, idx: usize) -> bool {
        let removed = self.nums.remove(idx);
        let safe = self.is_safe();
        if safe {
            log::debug!("Mostly holds: {:?} idx={}", self, idx);
        }
        self.nums.insert(idx, removed);

        safe
    }
}

impl Default for Report {
    fn default() -> Self {
        Self { nums: Vec::new() }
    }
}

impl TryFrom<&str> for Report {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut l = Self::default();

        for num in value.split(" ") {
            if num.len() == 0 {
                continue;
            }

            match num.parse::<u64>() {
                Ok(d) => l.nums.push(d),
                Err(_) => {}
            }
        }

        Ok(l)
    }
}

#[derive(Copy, Clone, Debug)]
enum Direction {
    Increasing,
    Decreasing,
}

impl Direction {
    fn from(a: u64, b: u64) -> Self {
        match a > b {
            true => Self::Decreasing,
            false => Self::Increasing,
        }
    }

    fn holds(&self, a: u64, b: u64) -> bool {
        if a == b {
            return false;
        }

        match *self {
            Direction::Increasing => {
                if a > b {
                    false
                } else {
                    (b - a) <= 3
                }
            }
            Direction::Decreasing => {
                if b > a {
                    false
                } else {
                    (a - b) <= 3
                }
            }
        }
    }
}
