//! Day 1.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut l = Lists::try_from(input)?;
        l.sort();
        log::info!("Total: {}", l.total_distance());
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut l = Lists::try_from(input)?;
        log::info!("Total: {}", l.similarity());
        Ok(())
    }
}

#[derive(Clone)]
struct Lists {
    left: Vec<u64>,
    right: Vec<u64>,
}

impl Lists {
    fn sort(&mut self) {
        self.left.sort();
        self.right.sort();
    }

    fn total_distance(&self) -> u64 {
        self.left
            .iter()
            .zip(self.right.iter())
            .fold(0u64, |tot, (l, r)| tot + r.abs_diff(*l))
    }

    fn similarity(&self) -> u64 {
        // NOTE: If sorted first, this could likely be done in a single loop.
        // Maps+sets are significantly easier, though.

        let mut distr = HashMap::<u64, u64>::new();
        for item in &self.right {
            if let Some(count) = distr.get_mut(item) {
                *count = *count + 1;
            } else {
                distr.insert(*item, 1);
            }
        }

        let mut sim: u64 = 0;
        let mut counted = HashSet::<u64>::new();
        for item in &self.left {
            if counted.contains(item) {
                continue;
            }
            let count = match distr.get(item) {
                Some(c) => *c,
                None => 0,
            };
            sim += *item * count;
        }

        sim
    }
}

impl Default for Lists {
    fn default() -> Self {
        Self {
            left: Vec::new(),
            right: Vec::new(),
        }
    }
}

impl TryFrom<&str> for Lists {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut l = Lists::default();

        for (y, line) in value.split("\n").enumerate() {
            if line.len() == 0 {
                continue;
            }

            let nums = line.split(" ");
            for num in nums {
                match num.parse::<u64>() {
                    Ok(d) => {
                        if l.left.len() == l.right.len() {
                            l.left.push(d);
                        } else {
                            l.right.push(d);
                        }
                    }
                    Err(_) => {}
                }
            }
            if l.left.len() != l.right.len() {
                bail!("Sides are uneven!");
            }
        }

        Ok(l)
    }
}
