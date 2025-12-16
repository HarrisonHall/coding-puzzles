//! Day 12.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut s = Problem::try_from(input)?;
        let total = s.total_solvable()?;
        log::info!("Total: {}", total);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Problem {
    shapes: Vec<Shape>,
    regions: Vec<Region>,
}

impl Problem {
    fn total_solvable(&self) -> Result<u32> {
        let total_regions = self.regions.len();
        let mut total = 0u32;
        for (i, region) in self.regions.iter().enumerate() {
            log::info!("Region {}/{}", i + 1, total_regions);
        }
        Ok(total)
    }
}

impl Default for Problem {
    fn default() -> Self {
        Self {
            shapes: Vec::new(),
            regions: Vec::new(),
        }
    }
}

impl TryFrom<&str> for Problem {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut s = Self::default();

        let mut lines = value.split("\n");
        loop {
            let line = lines.next();
            if line.is_none() {
                break;
            }
            let line = line.unwrap();

            if line.is_empty() {
                continue;
            }

            if line.ends_with(":") {
                log::debug!("Parsing shape {}", s.shapes.len());
                s.shapes.push(Shape::from_lines(
                    lines.next().unwrap(),
                    lines.next().unwrap(),
                    lines.next().unwrap(),
                )?);
            } else {
                log::debug!("Parsing region {}", s.regions.len());
                s.regions.push(Region::try_from(line)?);
            }
        }

        Ok(s)
    }
}

const SHAPE_SIZE: usize = 3;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Default)]
struct Shape {
    presents: [bool; SHAPE_SIZE * SHAPE_SIZE],
}

impl Shape {
    fn from_lines(a: &str, b: &str, c: &str) -> Result<Self> {
        let mut s = Self::default();

        let mut count = 0usize;
        for line in &[a, b, c] {
            for c in line.chars() {
                s.presents[count] = match c {
                    '#' => true,
                    '.' => false,
                    _ => bail!("Invalid present in shape: '{c}'"),
                };
                count += 1;
            }
        }

        Ok(s)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Region {
    /// Width of region.
    width: usize,
    /// Height of region.
    length: usize,
    /// Map shape index to count.
    requirements: Vec<usize>,
}

impl Region {
    fn meets_requirements(&self) -> bool {
        todo!()
    }
}

impl TryFrom<&str> for Region {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut r = Self::default();
        for (i, part) in value.split(": ").enumerate() {
            if i == 0 {
                let mut nums = part.split("x");
                r.width = nums.next().unwrap().parse()?;
                r.length = nums.next().unwrap().parse()?;
                continue;
            }
            if i == 1 {
                for (j, num) in part.split(" ").enumerate() {
                    r.requirements.push(num.parse()?);
                }
                continue;
            }
            bail!("Too many sections of Region: `{part}`");
        }
        Ok(r)
    }
}
