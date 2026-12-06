//! Day 1.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut counts: HashMap<usize, usize> = HashMap::new();

        for line in input.split("\n") {
            if line.trim().is_empty() {
                continue;
            }

            let x: usize = match line.trim().parse() {
                Ok(x) => x,
                Err(_) => continue,
            };
            if let Some(count) = counts.get_mut(&x) {
                *count += 1;
            } else {
                counts.insert(x, 1);
            }
        }

        let mut heap = std::collections::BinaryHeap::new();
        for (id, count) in counts.iter() {
            heap.push(CGACountCommon {
                id: *id,
                count: *count,
            });
        }

        println!("Heap: {}", heap.len());

        let a = heap.pop().unwrap();
        let b = heap.pop().unwrap();
        let c = heap.pop().unwrap();
        log::info!("Best 3: {a:?} {b:?} {c:?}");
        log::info!("Product: {}", a.id * b.id * c.id);

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut counts: HashMap<usize, usize> = HashMap::new();

        for line in input.split("\n") {
            if line.trim().is_empty() {
                continue;
            }

            let x: usize = match line.trim().parse() {
                Ok(x) => x,
                Err(_) => continue,
            };
            if let Some(count) = counts.get_mut(&x) {
                *count += 1;
            } else {
                counts.insert(x, 1);
            }
        }

        let mut heap = std::collections::BinaryHeap::new();
        for (id, count) in counts.iter() {
            heap.push(CGACountUncommon {
                id: *id,
                count: *count,
            });
        }

        println!("Heap: {}", heap.len());

        let a = heap.pop().unwrap();
        let b = heap.pop().unwrap();
        let c = heap.pop().unwrap();
        log::info!("Lowest 3: {a:?} {b:?} {c:?}");
        log::info!("Product: {}", a.id * b.id * c.id);

        Ok(())
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct CGACountCommon {
    id: usize,
    count: usize,
}

impl Ord for CGACountCommon {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
        // other.count.cmp(&self.count)
    }
}

impl PartialOrd for CGACountCommon {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct CGACountUncommon {
    id: usize,
    count: usize,
}

impl Ord for CGACountUncommon {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.count.cmp(&self.count)
    }
}

impl PartialOrd for CGACountUncommon {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
