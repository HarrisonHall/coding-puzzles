//! Day 2.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut current = WayPoint::R;
        let mut distance: usize = 0;

        for c in input.chars() {
            if c == '\n' || c == ' ' {
                continue;
            }

            let next = WayPoint::from_char(c)?;
            distance += current.distance_to(next) as usize;
            current = next;
        }

        log::info!("Distance: {}", distance);

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut current = WayPoint::R;
        let mut distance: usize = 0;

        let mut waypoints: Vec<WayPoint> = Vec::new();

        // For max distance, we need to sort R -> V -> B -> G -> Y -> O

        for c in input.chars() {
            if c == '\n' || c == ' ' {
                continue;
            }

            waypoints.push(WayPoint::from_char(c)?);
        }

        waypoints.sort_by(|a, b| a.max_dist_heuristic().cmp(&b.max_dist_heuristic()));
        waypoints.reverse();

        for w in &waypoints {
            distance += current.distance_to(*w) as usize;
            current = *w;
        }

        log::info!("Distance: {}", distance);

        Ok(())
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum WayPoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl WayPoint {
    fn from_char(value: char) -> Result<Self> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => bail!("Invalid value: '{value:?}'"),
        }
    }

    fn from_str(value: &str) -> Result<Self> {
        if value.len() != 1 {
            bail!("Invalid len: '{value:?}'");
        }

        match value {
            "r" => Ok(Self::R),
            "o" => Ok(Self::O),
            "y" => Ok(Self::Y),
            "g" => Ok(Self::G),
            "b" => Ok(Self::B),
            "v" => Ok(Self::V),
            _ => bail!("Invalid value: '{value:?}'"),
        }
    }

    fn distance_to(&self, other: WayPoint) -> u8 {
        if other > *self {
            return other as u8 - *self as u8;
        }

        (other as u8 + 6) - *self as u8
    }

    fn max_dist_heuristic(&self) -> u8 {
        match *self {
            Self::R => 6,
            Self::V => 5,
            Self::B => 4,
            Self::G => 3,
            Self::Y => 2,
            Self::O => 1,
        }
    }
}
